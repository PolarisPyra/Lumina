=== FUN_1400a9230 1400a9230

undefined4 FUN_1400a9230(undefined8 param_1,undefined8 param_2,longlong param_3)

{
  int iVar1;
  
  iVar1 = *(int *)(param_3 + 0x48);
  if (iVar1 == 7) {
    return 1;
  }
  return CONCAT31((int3)((uint)iVar1 >> 8),iVar1 == 8);
}


=== FUN_1400a9250 1400a9250

undefined8 FUN_1400a9250(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  longlong *plVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined4 uVar9;
  undefined4 *puVar10;
  undefined8 uVar11;
  undefined1 local_18 [16];
  
  lVar4 = *(longlong *)(param_1 + 0x68);
  if (*(longlong *)(lVar4 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar4 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  lVar5 = *(longlong *)(lVar4 + 0xf8);
  plVar6 = *(longlong **)(lVar4 + 0x100);
  *(bool *)(param_1 + 0x78) = *(int *)(param_1 + 0x50) == 8;
  puVar10 = (undefined4 *)FUN_140010320(*(longlong *)(param_1 + 0x68) + 0x108,local_18,lVar5 + 0xf0)
  ;
  uVar9 = puVar10[1];
  uVar7 = puVar10[2];
  uVar8 = puVar10[3];
  *(undefined4 *)(param_1 + 0x7c) = *puVar10;
  *(undefined4 *)(param_1 + 0x80) = uVar9;
  *(undefined4 *)(param_1 + 0x84) = uVar7;
  *(undefined4 *)(param_1 + 0x88) = uVar8;
  if (*(int *)(param_1 + 0x80) == *(int *)(param_1 + 0x88)) {
    uVar11 = 0;
  }
  else {
    *(undefined1 *)(lVar5 + 0x108) = 1;
    *(undefined8 *)(lVar5 + 0x110) = 0;
    if (*(char *)(param_1 + 0x78) == '\0') {
      uVar9 = *(undefined4 *)(param_1 + 0x80);
    }
    else {
      uVar9 = *(undefined4 *)(param_1 + 0x88);
    }
    *(undefined4 *)(lVar5 + 0x10c) = uVar9;
    uVar11 = 1;
    *(undefined4 *)(lVar5 + 0x118) = 0x3f800000;
  }
  if (plVar6 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar6 + 1;
    lVar4 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar6)(plVar6);
      LOCK();
      piVar1 = (int *)((longlong)plVar6 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar6 + 8))(plVar6);
      }
    }
  }
  return uVar11;
}


=== FUN_1400a9340 1400a9340

void FUN_1400a9340(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  int *piVar1;
  longlong *plVar2;
  float fVar3;
  longlong lVar4;
  longlong lVar5;
  longlong *plVar6;
  int iVar7;
  int iVar8;
  undefined1 local_28 [24];
  int local_10;
  
  lVar4 = *(longlong *)(param_1 + 0x68);
  if (*(longlong *)(lVar4 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar4 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  lVar5 = *(longlong *)(lVar4 + 0xf8);
  plVar6 = *(longlong **)(lVar4 + 0x100);
  fVar3 = *(float *)(*(longlong *)(param_1 + 0x68) + 0x3d8);
  FUN_140010460(*(longlong *)(param_1 + 0x68) + 0x108,local_28,(int)((float)(int)param_3 * fVar3),
                (int)((float)(int)((ulonglong)param_3 >> 0x20) * fVar3));
  if (*(char *)(param_1 + 0x78) == '\0') {
    iVar8 = *(int *)(param_1 + 0x80);
    local_10 = local_10 - iVar8;
    if (local_10 < 1) goto LAB_1400a9407;
    iVar7 = *(int *)(param_1 + 0x88);
  }
  else {
    iVar8 = *(int *)(param_1 + 0x88);
    local_10 = local_10 - iVar8;
    if (-1 < local_10) goto LAB_1400a9407;
    iVar7 = *(int *)(param_1 + 0x80);
  }
  *(float *)(lVar5 + 0x118) = (float)local_10 / (float)(iVar7 - iVar8);
LAB_1400a9407:
  RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
  if (plVar6 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar6 + 1;
    lVar4 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar6)(plVar6);
      LOCK();
      piVar1 = (int *)((longlong)plVar6 + 0xc);
      iVar8 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar8 == 1) {
        (**(code **)(*plVar6 + 8))(plVar6);
      }
    }
  }
  return;
}


=== FUN_1400a9470 1400a9470

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400a9470(longlong param_1)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  int iVar4;
  longlong *plVar5;
  undefined8 *puVar6;
  longlong *plVar7;
  longlong lVar8;
  uint uVar9;
  longlong *plVar10;
  longlong *plVar11;
  longlong lVar12;
  longlong *plVar13;
  longlong *plVar14;
  longlong *plVar15;
  undefined1 auStack_1b8 [32];
  undefined4 local_198;
  longlong local_188;
  longlong *local_180;
  longlong *local_178;
  longlong *local_170;
  longlong *local_168;
  longlong *plStack_160;
  longlong *local_148;
  longlong *local_140;
  longlong *local_138;
  longlong local_130;
  longlong *local_128;
  longlong *local_120;
  longlong *local_118;
  longlong *local_110;
  longlong *local_108;
  longlong *local_100;
  longlong *local_f8;
  longlong *local_f0;
  longlong **local_e8;
  undefined8 local_e0;
  longlong *local_d8;
  longlong *plStack_d0;
  longlong *local_c8;
  longlong *plStack_c0;
  longlong *local_b8;
  longlong lStack_b0;
  longlong local_a8;
  longlong *plStack_a0;
  longlong local_98;
  longlong *plStack_90;
  longlong local_88;
  longlong *plStack_80;
  longlong local_78;
  longlong *plStack_70;
  longlong *local_68;
  longlong *plStack_60;
  longlong *local_58;
  longlong *plStack_50;
  longlong local_48;
  longlong *plStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_1b8;
  lVar8 = *(longlong *)(param_1 + 0x68);
  if (*(longlong *)(lVar8 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar8 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  lVar12 = *(longlong *)(lVar8 + 0xf8);
  plVar11 = *(longlong **)(lVar8 + 0x100);
  local_b8 = (longlong *)0x0;
  lStack_b0 = 0;
  local_188 = param_1;
  local_138 = plVar11;
  local_130 = lVar12;
  local_48 = lVar12;
  plStack_40 = plVar11;
  local_b8 = (longlong *)FUN_1400f3188(0x30);
  *local_b8 = (longlong)local_b8;
  local_b8[1] = (longlong)local_b8;
  local_b8[2] = (longlong)local_b8;
  *(undefined2 *)(local_b8 + 3) = 0x101;
  local_140 = *(longlong **)(lVar12 + 0xf0);
  plVar15 = *(longlong **)(lVar12 + 0xf8);
  local_180 = plVar15;
  if (local_140 != plVar15) {
    do {
      plVar11 = local_140;
      local_78 = 0;
      plStack_70 = (longlong *)0x0;
      local_198 = 0;
      local_78 = FUN_1402cebe8(*local_140,0,&ChuniChartObject::RTTI_Type_Descriptor,
                               &ChuniNote::RTTI_Type_Descriptor);
      if (local_78 == 0) {
        local_78 = 0;
        plStack_70 = (longlong *)0x0;
      }
      else {
        if (plVar11[1] != 0) {
          LOCK();
          piVar1 = (int *)(plVar11[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        plStack_70 = (longlong *)plVar11[1];
      }
      lVar8 = local_78;
      local_148 = plStack_70;
      if (local_78 == 0) {
        local_68 = (longlong *)0x0;
        plStack_60 = (longlong *)0x0;
        local_198 = 0;
        local_68 = (longlong *)
                   FUN_1402cebe8(*plVar11,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                 &ChuniChartEventBPMChange::RTTI_Type_Descriptor);
        if (local_68 == (longlong *)0x0) {
          local_68 = (longlong *)0x0;
          plStack_60 = (longlong *)0x0;
        }
        else {
          if (plVar11[1] != 0) {
            LOCK();
            piVar1 = (int *)(plVar11[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          plStack_60 = (longlong *)plVar11[1];
        }
        plVar10 = plStack_60;
        plVar15 = local_68;
        local_170 = plStack_60;
        if (local_68 == (longlong *)0x0) {
          local_58 = (longlong *)0x0;
          plStack_50 = (longlong *)0x0;
          local_198 = 0;
          local_58 = (longlong *)
                     FUN_1402cebe8(*plVar11,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                   &ChuniChartEventTimeline::RTTI_Type_Descriptor);
          if (local_58 == (longlong *)0x0) {
            local_58 = (longlong *)0x0;
            plStack_50 = (longlong *)0x0;
          }
          else {
            if (plVar11[1] != 0) {
              LOCK();
              piVar1 = (int *)(plVar11[1] + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            plStack_50 = (longlong *)plVar11[1];
          }
          plVar10 = plStack_50;
          plVar15 = local_58;
          local_178 = plStack_50;
          if (local_58 == (longlong *)0x0) {
            local_c8 = (longlong *)0x0;
            plStack_c0 = (longlong *)0x0;
            local_198 = 0;
            local_c8 = (longlong *)
                       FUN_1402cebe8(*plVar11,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                     &ChuniChartEventNoteSpeedModifier::RTTI_Type_Descriptor);
            lVar8 = local_188;
            if (local_c8 == (longlong *)0x0) {
              local_c8 = (longlong *)0x0;
              plStack_c0 = (longlong *)0x0;
            }
            else {
              if (plVar11[1] != 0) {
                LOCK();
                piVar1 = (int *)(plVar11[1] + 8);
                *piVar1 = *piVar1 + 1;
                UNLOCK();
              }
              plStack_c0 = (longlong *)plVar11[1];
            }
            plVar10 = plStack_c0;
            plVar15 = local_c8;
            if (local_c8 == (longlong *)0x0) {
              param_1 = local_188;
            }
            else {
              iVar4 = FUN_1400aa860(local_188,(int)local_c8[4]);
              lVar8 = *(longlong *)(*(longlong *)(*(longlong *)(lVar8 + 0x68) + 0xe8) + 0x180);
              for (plVar14 = *(longlong **)(lVar8 + 0x388); plVar14 != *(longlong **)(lVar8 + 0x390)
                  ; plVar14 = plVar14 + 2) {
                if (iVar4 == *(int *)(*plVar14 + 0x20)) {
                  if (plVar14[1] != 0) {
                    LOCK();
                    piVar1 = (int *)(plVar14[1] + 8);
                    *piVar1 = *piVar1 + 1;
                    UNLOCK();
                  }
                  local_88 = *plVar14;
                  plStack_80 = (longlong *)plVar14[1];
                  goto LAB_1400aa2af;
                }
              }
              local_88 = 0;
              plStack_80 = (longlong *)0x0;
LAB_1400aa2af:
              if ((local_88 != 0) && (local_88 != *plVar11)) {
                plVar11 = (longlong *)FUN_1400f3188(0x30);
                if (plVar11 == (longlong *)0x0) {
                  plVar11 = (longlong *)0x0;
                }
                else {
                  *plVar11 = 0;
                  plVar11[1] = 0;
                  *(undefined4 *)(plVar11 + 1) = 1;
                  *(undefined4 *)((longlong)plVar11 + 0xc) = 1;
                  *plVar11 = (longlong)
                             std::
                             _Ref_count_obj2<UndoActionEventDelete<ChuniChartEventNoteSpeedModifier>_>
                             ::vftable;
                  plVar11[2] = 0;
                  plVar11[3] = 0;
                  plVar11[4] = 0;
                  plVar11[5] = 0;
                  *(undefined1 *)(plVar11 + 3) = 0;
                  plVar11[4] = 0;
                  plVar11[5] = 0;
                  plVar11[2] = (longlong)
                               UndoActionEventDelete<ChuniChartEventNoteSpeedModifier>::vftable;
                }
                plVar14 = plVar11 + 2;
                if (plStack_80 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
                  UNLOCK();
                }
                plVar11[4] = local_88;
                plVar7 = (longlong *)plVar11[5];
                plVar11[5] = (longlong)plStack_80;
                local_d8 = plVar14;
                plStack_d0 = plVar11;
                if (plVar7 != (longlong *)0x0) {
                  LOCK();
                  plVar13 = plVar7 + 1;
                  lVar8 = *plVar13;
                  *(int *)plVar13 = (int)*plVar13 + -1;
                  UNLOCK();
                  if ((int)lVar8 == 1) {
                    (**(code **)*plVar7)(plVar7);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar7 + 0xc);
                    iVar2 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar2 == 1) {
                      (**(code **)(*plVar7 + 8))(plVar7);
                    }
                  }
                }
                lVar8 = *(longlong *)(*(longlong *)(*(longlong *)(local_188 + 0x68) + 0xe8) + 400);
                if (plVar11 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
                  UNLOCK();
                }
                local_f8 = plVar14;
                local_f0 = plVar11;
                if (((plVar14 != (longlong *)0x0) && (0 < *(int *)(lVar8 + 0x10))) &&
                   ((char)plVar11[3] == '\0')) {
                  *(undefined1 *)(plVar11 + 3) = 1;
                  puVar6 = *(undefined8 **)(lVar8 + 0x30);
                  if (puVar6 == *(undefined8 **)(lVar8 + 0x38)) {
                    FUN_140020c00(lVar8 + 0x28,puVar6,&local_f8);
                  }
                  else {
                    *puVar6 = 0;
                    puVar6[1] = 0;
                    if (plVar11 != (longlong *)0x0) {
                      LOCK();
                      *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
                      UNLOCK();
                    }
                    *puVar6 = plVar14;
                    puVar6[1] = plVar11;
                    *(longlong *)(lVar8 + 0x30) = *(longlong *)(lVar8 + 0x30) + 0x10;
                  }
                }
                plVar14 = local_f0;
                if (local_f0 != (longlong *)0x0) {
                  LOCK();
                  plVar7 = local_f0 + 1;
                  lVar8 = *plVar7;
                  *(int *)plVar7 = (int)*plVar7 + -1;
                  UNLOCK();
                  if ((int)lVar8 == 1) {
                    (**(code **)*local_f0)(local_f0);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar14 + 0xc);
                    iVar2 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar2 == 1) {
                      (**(code **)(*plVar14 + 8))(plVar14);
                    }
                  }
                }
                lVar8 = *(longlong *)(*(longlong *)(*(longlong *)(local_188 + 0x68) + 0xe8) + 0x180)
                ;
                if (*(longlong **)(lVar8 + 0x388) != *(longlong **)(lVar8 + 0x390)) {
                  plVar14 = *(longlong **)(lVar8 + 0x388);
                  do {
                    plVar7 = plVar14 + 2;
                    if (*(int *)(local_88 + 8) == *(int *)(*plVar14 + 8)) {
                      FUN_14004d050();
                      FUN_1400206a0(*(longlong *)(lVar8 + 0x390) + -0x10);
                      *(longlong *)(lVar8 + 0x390) = *(longlong *)(lVar8 + 0x390) + -0x10;
                      break;
                    }
                    plVar14 = plVar7;
                  } while (plVar7 != *(longlong **)(lVar8 + 0x390));
                }
                if (plVar11 != (longlong *)0x0) {
                  LOCK();
                  plVar14 = plVar11 + 1;
                  lVar8 = *plVar14;
                  *(int *)plVar14 = (int)*plVar14 + -1;
                  UNLOCK();
                  if ((int)lVar8 == 1) {
                    (**(code **)*plVar11)(plVar11);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar11 + 0xc);
                    iVar2 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar2 == 1) {
                      (**(code **)(*plVar11 + 8))(plVar11);
                    }
                  }
                }
              }
              local_d8 = (longlong *)0x0;
              plStack_d0 = (longlong *)0x0;
              FUN_1400acdd0(*(longlong *)(*(longlong *)(local_188 + 0x68) + 0xe8) + 0x248,&local_d8,
                            (int)plVar15[1]);
              plVar11 = local_d8;
              if ((char)local_d8[4] == '\0') {
                if (plVar10 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
                  UNLOCK();
                }
                local_d8[2] = (longlong)plVar15;
                plVar14 = (longlong *)local_d8[3];
                local_d8[3] = (longlong)plVar10;
                if (plVar14 != (longlong *)0x0) {
                  LOCK();
                  plVar7 = plVar14 + 1;
                  lVar8 = *plVar7;
                  *(int *)plVar7 = (int)*plVar7 + -1;
                  UNLOCK();
                  if ((int)lVar8 == 1) {
                    (**(code **)*plVar14)(plVar14);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar14 + 0xc);
                    iVar2 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar2 == 1) {
                      (**(code **)(*plVar14 + 8))(plVar14);
                    }
                  }
                }
                (**(code **)(*plVar15 + 0x10))(plVar15,plVar11 + 5);
                *(undefined1 *)(plVar11 + 4) = 1;
              }
              *(int *)(plVar15 + 4) = iVar4;
              (**(code **)(*plVar15 + 0x10))(plVar15);
              plVar15 = plStack_d0;
              param_1 = local_188;
              lVar8 = *(longlong *)(*(longlong *)(*(longlong *)(local_188 + 0x68) + 0xe8) + 400);
              if (plStack_d0 != (longlong *)0x0) {
                LOCK();
                *(int *)(plStack_d0 + 1) = (int)plStack_d0[1] + 1;
                UNLOCK();
              }
              local_168 = local_d8;
              plStack_160 = plStack_d0;
              if ((0 < *(int *)(lVar8 + 0x10)) && ((char)plVar11[1] == '\0')) {
                *(undefined1 *)(plVar11 + 1) = 1;
                puVar6 = *(undefined8 **)(lVar8 + 0x30);
                if (puVar6 == *(undefined8 **)(lVar8 + 0x38)) {
                  FUN_140020c00(lVar8 + 0x28,puVar6,&local_168);
                }
                else {
                  *puVar6 = 0;
                  puVar6[1] = 0;
                  if (plStack_d0 != (longlong *)0x0) {
                    LOCK();
                    *(int *)(plStack_d0 + 1) = (int)plStack_d0[1] + 1;
                    UNLOCK();
                  }
                  *puVar6 = plVar11;
                  puVar6[1] = plStack_d0;
                  *(longlong *)(lVar8 + 0x30) = *(longlong *)(lVar8 + 0x30) + 0x10;
                }
              }
              plVar11 = plStack_160;
              if (plStack_160 != (longlong *)0x0) {
                LOCK();
                plVar14 = plStack_160 + 1;
                lVar8 = *plVar14;
                *(int *)plVar14 = (int)*plVar14 + -1;
                UNLOCK();
                if ((int)lVar8 == 1) {
                  (**(code **)*plStack_160)(plStack_160);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar11 + 0xc);
                  iVar4 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar4 == 1) {
                    (**(code **)(*plVar11 + 8))(plVar11);
                  }
                }
              }
              if (plVar15 != (longlong *)0x0) {
                LOCK();
                plVar11 = plVar15 + 1;
                lVar8 = *plVar11;
                *(int *)plVar11 = (int)*plVar11 + -1;
                UNLOCK();
                if ((int)lVar8 == 1) {
                  (**(code **)*plVar15)(plVar15);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar15 + 0xc);
                  iVar4 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar4 == 1) {
                    (**(code **)(*plVar15 + 8))(plVar15);
                  }
                }
              }
              plVar11 = plStack_80;
              if (plStack_80 != (longlong *)0x0) {
                LOCK();
                plVar15 = plStack_80 + 1;
                lVar8 = *plVar15;
                *(int *)plVar15 = (int)*plVar15 + -1;
                UNLOCK();
                if ((int)lVar8 == 1) {
                  (**(code **)*plStack_80)(plStack_80);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar11 + 0xc);
                  iVar4 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar4 == 1) {
                    (**(code **)(*plVar11 + 8))(plVar11);
                  }
                }
              }
            }
            if (plVar10 != (longlong *)0x0) {
              LOCK();
              plVar11 = plVar10 + 1;
              lVar8 = *plVar11;
              *(int *)plVar11 = (int)*plVar11 + -1;
              UNLOCK();
              if ((int)lVar8 == 1) {
                (**(code **)*plVar10)(plVar10);
                LOCK();
                piVar1 = (int *)((longlong)plVar10 + 0xc);
                iVar4 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar4 != 1) goto LAB_1400aa6de;
                lVar8 = *plVar10;
LAB_1400aa6da:
                (**(code **)(lVar8 + 8))(plVar10);
              }
            }
          }
          else {
            iVar4 = FUN_1400aa860(param_1,(int)local_58[4]);
            lVar8 = *(longlong *)(*(longlong *)(*(longlong *)(local_188 + 0x68) + 0xe8) + 0x180);
            plVar14 = *(longlong **)(lVar8 + 0x348);
            plVar7 = *(longlong **)(lVar8 + 0x340);
            if (plVar7 == plVar14) {
LAB_1400a9e03:
              local_98 = 0;
              plStack_90 = (longlong *)0x0;
            }
            else {
              do {
                if ((*(int *)((longlong)plVar15 + 0x24) == *(int *)(*plVar7 + 0x24)) &&
                   (iVar4 == *(int *)(*plVar7 + 0x20))) break;
                plVar7 = plVar7 + 2;
              } while (plVar7 != plVar14);
              if (plVar7 == plVar14) goto LAB_1400a9e03;
              if (plVar7[1] != 0) {
                LOCK();
                piVar1 = (int *)(plVar7[1] + 8);
                *piVar1 = *piVar1 + 1;
                UNLOCK();
              }
              local_98 = *plVar7;
              plStack_90 = (longlong *)plVar7[1];
            }
            if ((local_98 != 0) && (local_98 != *plVar11)) {
              local_d8 = (longlong *)FUN_1400f3188(0x30);
              if (local_d8 == (longlong *)0x0) {
                plVar11 = (longlong *)0x0;
              }
              else {
                *local_d8 = 0;
                local_d8[1] = 0;
                *(undefined4 *)(local_d8 + 1) = 1;
                *(undefined4 *)((longlong)local_d8 + 0xc) = 1;
                *local_d8 = (longlong)
                            std::_Ref_count_obj2<UndoActionEventDelete<ChuniChartEventTimeline>_>::
                            vftable;
                local_d8[2] = 0;
                local_d8[3] = 0;
                local_d8[4] = 0;
                local_d8[5] = 0;
                *(undefined1 *)(local_d8 + 3) = 0;
                local_d8[4] = 0;
                local_d8[5] = 0;
                local_d8[2] = (longlong)UndoActionEventDelete<ChuniChartEventTimeline>::vftable;
                plVar11 = local_d8;
              }
              plVar14 = plVar11 + 2;
              if (plStack_90 != (longlong *)0x0) {
                LOCK();
                *(int *)(plStack_90 + 1) = (int)plStack_90[1] + 1;
                UNLOCK();
              }
              plVar11[4] = local_98;
              plVar7 = (longlong *)plVar11[5];
              plVar11[5] = (longlong)plStack_90;
              local_c8 = plVar14;
              plStack_c0 = plVar11;
              if (plVar7 != (longlong *)0x0) {
                LOCK();
                plVar13 = plVar7 + 1;
                lVar8 = *plVar13;
                *(int *)plVar13 = (int)*plVar13 + -1;
                UNLOCK();
                if ((int)lVar8 == 1) {
                  (**(code **)*plVar7)(plVar7);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar7 + 0xc);
                  iVar2 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar2 == 1) {
                    (**(code **)(*plVar7 + 8))(plVar7);
                  }
                }
              }
              lVar8 = *(longlong *)(*(longlong *)(*(longlong *)(local_188 + 0x68) + 0xe8) + 400);
              if (plVar11 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
                UNLOCK();
              }
              local_108 = plVar14;
              local_100 = plVar11;
              if (((plVar14 != (longlong *)0x0) && (0 < *(int *)(lVar8 + 0x10))) &&
                 ((char)plVar11[3] == '\0')) {
                *(undefined1 *)(plVar11 + 3) = 1;
                puVar6 = *(undefined8 **)(lVar8 + 0x30);
                if (puVar6 == *(undefined8 **)(lVar8 + 0x38)) {
                  FUN_140020c00(lVar8 + 0x28,puVar6,&local_108);
                }
                else {
                  *puVar6 = 0;
                  puVar6[1] = 0;
                  if (plVar11 != (longlong *)0x0) {
                    LOCK();
                    *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
                    UNLOCK();
                  }
                  *puVar6 = plVar14;
                  puVar6[1] = plVar11;
                  *(longlong *)(lVar8 + 0x30) = *(longlong *)(lVar8 + 0x30) + 0x10;
                }
              }
              plVar14 = local_100;
              if (local_100 != (longlong *)0x0) {
                LOCK();
                plVar7 = local_100 + 1;
                lVar8 = *plVar7;
                *(int *)plVar7 = (int)*plVar7 + -1;
                UNLOCK();
                if ((int)lVar8 == 1) {
                  (**(code **)*local_100)(local_100);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar14 + 0xc);
                  iVar2 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar2 == 1) {
                    (**(code **)(*plVar14 + 8))(plVar14);
                  }
                }
              }
              lVar8 = *(longlong *)(*(longlong *)(*(longlong *)(local_188 + 0x68) + 0xe8) + 0x180);
              if (*(longlong **)(lVar8 + 0x340) != *(longlong **)(lVar8 + 0x348)) {
                plVar14 = *(longlong **)(lVar8 + 0x340);
                do {
                  plVar7 = plVar14 + 2;
                  if (*(int *)(local_98 + 8) == *(int *)(*plVar14 + 8)) {
                    FUN_14004d050();
                    FUN_1400206a0(*(longlong *)(lVar8 + 0x348) + -0x10);
                    *(longlong *)(lVar8 + 0x348) = *(longlong *)(lVar8 + 0x348) + -0x10;
                    break;
                  }
                  plVar14 = plVar7;
                } while (plVar7 != *(longlong **)(lVar8 + 0x348));
              }
              if (plVar11 != (longlong *)0x0) {
                LOCK();
                plVar14 = plVar11 + 1;
                lVar8 = *plVar14;
                *(int *)plVar14 = (int)*plVar14 + -1;
                UNLOCK();
                if ((int)lVar8 == 1) {
                  (**(code **)*plVar11)(plVar11);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar11 + 0xc);
                  iVar2 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar2 == 1) {
                    (**(code **)(*plVar11 + 8))(plVar11);
                  }
                }
              }
            }
            local_d8 = (longlong *)0x0;
            plStack_d0 = (longlong *)0x0;
            FUN_1400aceb0(*(longlong *)(*(longlong *)(local_188 + 0x68) + 0xe8) + 0x238,&local_d8,
                          (int)plVar15[1]);
            plVar11 = local_d8;
            if ((char)local_d8[4] == '\0') {
              if (plVar10 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
                UNLOCK();
              }
              local_d8[2] = (longlong)plVar15;
              plVar14 = (longlong *)local_d8[3];
              local_d8[3] = (longlong)plVar10;
              if (plVar14 != (longlong *)0x0) {
                LOCK();
                plVar10 = plVar14 + 1;
                lVar8 = *plVar10;
                *(int *)plVar10 = (int)*plVar10 + -1;
                UNLOCK();
                if ((int)lVar8 == 1) {
                  (**(code **)*plVar14)(plVar14);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar14 + 0xc);
                  iVar2 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar2 == 1) {
                    (**(code **)(*plVar14 + 8))(plVar14);
                  }
                }
              }
              (**(code **)(*plVar15 + 0x10))(plVar15,plVar11 + 5);
              *(undefined1 *)(plVar11 + 4) = 1;
            }
            *(int *)(plVar15 + 4) = iVar4;
            (**(code **)(*plVar15 + 0x10))(plVar15);
            plVar15 = plStack_d0;
            param_1 = local_188;
            lVar8 = *(longlong *)(*(longlong *)(*(longlong *)(local_188 + 0x68) + 0xe8) + 400);
            if (plStack_d0 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_d0 + 1) = (int)plStack_d0[1] + 1;
              UNLOCK();
            }
            local_c8 = local_d8;
            plStack_c0 = plStack_d0;
            if ((0 < *(int *)(lVar8 + 0x10)) && ((char)plVar11[1] == '\0')) {
              *(undefined1 *)(plVar11 + 1) = 1;
              puVar6 = *(undefined8 **)(lVar8 + 0x30);
              if (puVar6 == *(undefined8 **)(lVar8 + 0x38)) {
                FUN_140020c00(lVar8 + 0x28,puVar6,&local_c8);
              }
              else {
                *puVar6 = 0;
                puVar6[1] = 0;
                if (plStack_d0 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plStack_d0 + 1) = (int)plStack_d0[1] + 1;
                  UNLOCK();
                }
                *puVar6 = plVar11;
                puVar6[1] = plStack_d0;
                *(longlong *)(lVar8 + 0x30) = *(longlong *)(lVar8 + 0x30) + 0x10;
              }
            }
            plVar11 = plStack_c0;
            if (plStack_c0 != (longlong *)0x0) {
              LOCK();
              plVar10 = plStack_c0 + 1;
              lVar8 = *plVar10;
              *(int *)plVar10 = (int)*plVar10 + -1;
              UNLOCK();
              if ((int)lVar8 == 1) {
                (**(code **)*plStack_c0)(plStack_c0);
                LOCK();
                piVar1 = (int *)((longlong)plVar11 + 0xc);
                iVar4 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar4 == 1) {
                  (**(code **)(*plVar11 + 8))(plVar11);
                }
              }
            }
            if (plVar15 != (longlong *)0x0) {
              LOCK();
              plVar11 = plVar15 + 1;
              lVar8 = *plVar11;
              *(int *)plVar11 = (int)*plVar11 + -1;
              UNLOCK();
              if ((int)lVar8 == 1) {
                (**(code **)*plVar15)(plVar15);
                LOCK();
                piVar1 = (int *)((longlong)plVar15 + 0xc);
                iVar4 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar4 == 1) {
                  (**(code **)(*plVar15 + 8))(plVar15);
                }
              }
            }
            plVar10 = plStack_90;
            if (plStack_90 != (longlong *)0x0) {
              LOCK();
              plVar11 = plStack_90 + 1;
              lVar8 = *plVar11;
              *(int *)plVar11 = (int)*plVar11 + -1;
              UNLOCK();
              if ((int)lVar8 == 1) {
                (**(code **)*plStack_90)(plStack_90);
                LOCK();
                piVar1 = (int *)((longlong)plVar10 + 0xc);
                iVar4 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar4 == 1) {
                  lVar8 = *plVar10;
                  goto LAB_1400aa6da;
                }
              }
            }
          }
LAB_1400aa6de:
          plVar11 = local_178;
        }
        else {
          iVar4 = FUN_1400aa860(param_1,(int)local_68[4]);
          lVar8 = *(longlong *)(*(longlong *)(*(longlong *)(local_188 + 0x68) + 0xe8) + 0x180);
          for (plVar14 = *(longlong **)(lVar8 + 0x358); plVar14 != *(longlong **)(lVar8 + 0x360);
              plVar14 = plVar14 + 2) {
            if (iVar4 == *(int *)(*plVar14 + 0x20)) {
              if (plVar14[1] != 0) {
                LOCK();
                piVar1 = (int *)(plVar14[1] + 8);
                *piVar1 = *piVar1 + 1;
                UNLOCK();
              }
              local_a8 = *plVar14;
              plStack_a0 = (longlong *)plVar14[1];
              goto LAB_1400a9946;
            }
          }
          local_a8 = 0;
          plStack_a0 = (longlong *)0x0;
LAB_1400a9946:
          if ((local_a8 != 0) && (local_a8 != *plVar11)) {
            local_178 = (longlong *)FUN_1400f3188(0x30);
            if (local_178 == (longlong *)0x0) {
              plVar11 = (longlong *)0x0;
            }
            else {
              *local_178 = 0;
              local_178[1] = 0;
              *(undefined4 *)(local_178 + 1) = 1;
              *(undefined4 *)((longlong)local_178 + 0xc) = 1;
              *local_178 = (longlong)
                           std::_Ref_count_obj2<UndoActionEventDelete<ChuniChartEventBPMChange>_>::
                           vftable;
              local_178[2] = 0;
              local_178[3] = 0;
              local_178[4] = 0;
              local_178[5] = 0;
              *(undefined1 *)(local_178 + 3) = 0;
              local_178[4] = 0;
              local_178[5] = 0;
              local_178[2] = (longlong)UndoActionEventDelete<ChuniChartEventBPMChange>::vftable;
              plVar11 = local_178;
            }
            plVar14 = plVar11 + 2;
            if (plStack_a0 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_a0 + 1) = (int)plStack_a0[1] + 1;
              UNLOCK();
            }
            plVar11[4] = local_a8;
            plVar7 = (longlong *)plVar11[5];
            plVar11[5] = (longlong)plStack_a0;
            local_c8 = plVar14;
            plStack_c0 = plVar11;
            if (plVar7 != (longlong *)0x0) {
              LOCK();
              plVar13 = plVar7 + 1;
              lVar8 = *plVar13;
              *(int *)plVar13 = (int)*plVar13 + -1;
              UNLOCK();
              if ((int)lVar8 == 1) {
                (**(code **)*plVar7)(plVar7);
                LOCK();
                piVar1 = (int *)((longlong)plVar7 + 0xc);
                iVar2 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar2 == 1) {
                  (**(code **)(*plVar7 + 8))(plVar7);
                }
              }
            }
            lVar8 = *(longlong *)(*(longlong *)(*(longlong *)(local_188 + 0x68) + 0xe8) + 400);
            if (plVar11 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
              UNLOCK();
            }
            local_118 = plVar14;
            local_110 = plVar11;
            if (((plVar14 != (longlong *)0x0) && (0 < *(int *)(lVar8 + 0x10))) &&
               ((char)plVar11[3] == '\0')) {
              *(undefined1 *)(plVar11 + 3) = 1;
              puVar6 = *(undefined8 **)(lVar8 + 0x30);
              if (puVar6 == *(undefined8 **)(lVar8 + 0x38)) {
                FUN_140020c00(lVar8 + 0x28,puVar6,&local_118);
              }
              else {
                *puVar6 = 0;
                puVar6[1] = 0;
                if (plVar11 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
                  UNLOCK();
                }
                *puVar6 = plVar14;
                puVar6[1] = plVar11;
                *(longlong *)(lVar8 + 0x30) = *(longlong *)(lVar8 + 0x30) + 0x10;
              }
            }
            plVar14 = local_110;
            if (local_110 != (longlong *)0x0) {
              LOCK();
              plVar7 = local_110 + 1;
              lVar8 = *plVar7;
              *(int *)plVar7 = (int)*plVar7 + -1;
              UNLOCK();
              if ((int)lVar8 == 1) {
                (**(code **)*local_110)(local_110);
                LOCK();
                piVar1 = (int *)((longlong)plVar14 + 0xc);
                iVar2 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar2 == 1) {
                  (**(code **)(*plVar14 + 8))(plVar14);
                }
              }
            }
            lVar8 = *(longlong *)(*(longlong *)(*(longlong *)(local_188 + 0x68) + 0xe8) + 0x180);
            if (*(longlong **)(lVar8 + 0x358) != *(longlong **)(lVar8 + 0x360)) {
              plVar14 = *(longlong **)(lVar8 + 0x358);
              do {
                plVar7 = plVar14 + 2;
                if (*(int *)(local_a8 + 8) == *(int *)(*plVar14 + 8)) {
                  FUN_14004d050();
                  FUN_1400206a0(*(longlong *)(lVar8 + 0x360) + -0x10);
                  *(longlong *)(lVar8 + 0x360) = *(longlong *)(lVar8 + 0x360) + -0x10;
                  break;
                }
                plVar14 = plVar7;
              } while (plVar7 != *(longlong **)(lVar8 + 0x360));
            }
            if (plVar11 != (longlong *)0x0) {
              LOCK();
              plVar14 = plVar11 + 1;
              lVar8 = *plVar14;
              *(int *)plVar14 = (int)*plVar14 + -1;
              UNLOCK();
              if ((int)lVar8 == 1) {
                (**(code **)*plVar11)(plVar11);
                LOCK();
                piVar1 = (int *)((longlong)plVar11 + 0xc);
                iVar2 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar2 == 1) {
                  (**(code **)(*plVar11 + 8))(plVar11);
                }
              }
            }
          }
          local_d8 = (longlong *)0x0;
          plStack_d0 = (longlong *)0x0;
          FUN_1400acf90(*(longlong *)(*(longlong *)(local_188 + 0x68) + 0xe8) + 0x228,&local_d8,
                        (int)plVar15[1]);
          plVar11 = local_d8;
          if ((char)local_d8[4] == '\0') {
            if (plVar10 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
              UNLOCK();
            }
            local_d8[2] = (longlong)plVar15;
            plVar14 = (longlong *)local_d8[3];
            local_d8[3] = (longlong)plVar10;
            if (plVar14 != (longlong *)0x0) {
              LOCK();
              plVar10 = plVar14 + 1;
              lVar8 = *plVar10;
              *(int *)plVar10 = (int)*plVar10 + -1;
              UNLOCK();
              if ((int)lVar8 == 1) {
                (**(code **)*plVar14)(plVar14);
                LOCK();
                piVar1 = (int *)((longlong)plVar14 + 0xc);
                iVar2 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar2 == 1) {
                  (**(code **)(*plVar14 + 8))(plVar14);
                }
              }
            }
            (**(code **)(*plVar15 + 0x10))(plVar15,plVar11 + 5);
            *(undefined1 *)(plVar11 + 4) = 1;
          }
          *(int *)(plVar15 + 4) = iVar4;
          (**(code **)(*plVar15 + 0x10))(plVar15);
          plVar15 = plStack_d0;
          param_1 = local_188;
          lVar8 = *(longlong *)(*(longlong *)(*(longlong *)(local_188 + 0x68) + 0xe8) + 400);
          if (plStack_d0 != (longlong *)0x0) {
            LOCK();
            *(int *)(plStack_d0 + 1) = (int)plStack_d0[1] + 1;
            UNLOCK();
          }
          local_c8 = local_d8;
          plStack_c0 = plStack_d0;
          if ((0 < *(int *)(lVar8 + 0x10)) && ((char)plVar11[1] == '\0')) {
            *(undefined1 *)(plVar11 + 1) = 1;
            puVar6 = *(undefined8 **)(lVar8 + 0x30);
            if (puVar6 == *(undefined8 **)(lVar8 + 0x38)) {
              FUN_140020c00(lVar8 + 0x28,puVar6,&local_c8);
            }
            else {
              *puVar6 = 0;
              puVar6[1] = 0;
              if (plStack_d0 != (longlong *)0x0) {
                LOCK();
                *(int *)(plStack_d0 + 1) = (int)plStack_d0[1] + 1;
                UNLOCK();
              }
              *puVar6 = plVar11;
              puVar6[1] = plStack_d0;
              *(longlong *)(lVar8 + 0x30) = *(longlong *)(lVar8 + 0x30) + 0x10;
            }
          }
          plVar11 = plStack_c0;
          if (plStack_c0 != (longlong *)0x0) {
            LOCK();
            plVar10 = plStack_c0 + 1;
            lVar8 = *plVar10;
            *(int *)plVar10 = (int)*plVar10 + -1;
            UNLOCK();
            if ((int)lVar8 == 1) {
              (**(code **)*plStack_c0)(plStack_c0);
              LOCK();
              piVar1 = (int *)((longlong)plVar11 + 0xc);
              iVar4 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar4 == 1) {
                (**(code **)(*plVar11 + 8))(plVar11);
              }
            }
          }
          if (plVar15 != (longlong *)0x0) {
            LOCK();
            plVar11 = plVar15 + 1;
            lVar8 = *plVar11;
            *(int *)plVar11 = (int)*plVar11 + -1;
            UNLOCK();
            if ((int)lVar8 == 1) {
              (**(code **)*plVar15)(plVar15);
              LOCK();
              piVar1 = (int *)((longlong)plVar15 + 0xc);
              iVar4 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar4 == 1) {
                (**(code **)(*plVar15 + 8))(plVar15);
              }
            }
          }
          plVar11 = plStack_a0;
        }
        if (plVar11 != (longlong *)0x0) {
          LOCK();
          plVar15 = plVar11 + 1;
          lVar8 = *plVar15;
          *(int *)plVar15 = (int)*plVar15 + -1;
          UNLOCK();
          if ((int)lVar8 == 1) {
            (**(code **)*plVar11)(plVar11);
            LOCK();
            piVar1 = (int *)((longlong)plVar11 + 0xc);
            iVar4 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*plVar11 + 8))(plVar11);
            }
          }
        }
        plVar11 = local_170;
        if (local_170 != (longlong *)0x0) {
          LOCK();
          plVar15 = local_170 + 1;
          lVar8 = *plVar15;
          *(int *)plVar15 = (int)*plVar15 + -1;
          UNLOCK();
          if ((int)lVar8 == 1) {
            (**(code **)*local_170)(local_170);
            LOCK();
            piVar1 = (int *)((longlong)plVar11 + 0xc);
            iVar4 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*plVar11 + 8))(plVar11);
            }
          }
        }
        plVar15 = local_180;
      }
      else {
        local_170 = (longlong *)FUN_1400f3188(0x58);
        if (local_170 == (longlong *)0x0) {
          plVar11 = (longlong *)0x0;
        }
        else {
          *local_170 = 0;
          local_170[1] = 0;
          *(undefined4 *)(local_170 + 1) = 1;
          *(undefined4 *)((longlong)local_170 + 0xc) = 1;
          *local_170 = (longlong)std::_Ref_count_obj2<UndoActionNoteProperty>::vftable;
          local_170[2] = 0;
          local_170[3] = 0;
          local_170[4] = 0;
          local_170[5] = 0;
          local_170[6] = 0;
          local_170[7] = 0;
          local_170[8] = 0;
          local_170[9] = 0;
          *(undefined1 *)(local_170 + 3) = 0;
          local_170[2] = (longlong)UndoActionNoteProperty::vftable;
          local_170[4] = 0;
          local_170[5] = 0;
          *(undefined1 *)(local_170 + 6) = 0;
          local_170[7] = 0;
          local_170[8] = 0;
          local_170[9] = 0;
          local_170[10] = 0;
          plVar11 = local_170;
        }
        plVar10 = plVar11 + 2;
        local_c8 = plVar10;
        plStack_c0 = plVar11;
        FUN_1400eff70(plVar10,&local_78);
        uVar3 = FUN_1400aa860(param_1,*(undefined4 *)(lVar8 + 0x4c));
        *(undefined4 *)(lVar8 + 0x4c) = uVar3;
        FUN_1400f00e0(plVar10,&local_78);
        lVar8 = *(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 400);
        if (plVar11 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
          UNLOCK();
        }
        local_128 = plVar10;
        local_120 = plVar11;
        if (((plVar10 != (longlong *)0x0) && (0 < *(int *)(lVar8 + 0x10))) &&
           ((char)plVar11[3] == '\0')) {
          *(undefined1 *)(plVar11 + 3) = 1;
          puVar6 = *(undefined8 **)(lVar8 + 0x30);
          if (puVar6 == *(undefined8 **)(lVar8 + 0x38)) {
            FUN_140020c00(lVar8 + 0x28,puVar6,&local_128);
          }
          else {
            *puVar6 = 0;
            puVar6[1] = 0;
            if (plVar11 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
              UNLOCK();
            }
            *puVar6 = plVar10;
            puVar6[1] = plVar11;
            *(longlong *)(lVar8 + 0x30) = *(longlong *)(lVar8 + 0x30) + 0x10;
          }
        }
        plVar10 = local_120;
        if (local_120 != (longlong *)0x0) {
          LOCK();
          plVar14 = local_120 + 1;
          lVar8 = *plVar14;
          *(int *)plVar14 = (int)*plVar14 + -1;
          UNLOCK();
          if ((int)lVar8 == 1) {
            (**(code **)*local_120)(local_120);
            LOCK();
            piVar1 = (int *)((longlong)plVar10 + 0xc);
            iVar4 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*plVar10 + 8))(plVar10);
            }
          }
        }
        local_d8 = (longlong *)0x0;
        plStack_d0 = (longlong *)0x0;
        FUN_140047d60();
        plVar7 = local_b8;
        plVar14 = plStack_d0;
        plVar10 = local_d8;
        if (local_d8 != (longlong *)0x0) {
          local_168 = (longlong *)local_b8[1];
          uVar9 = 0;
          plVar13 = local_b8;
          if (*(char *)((longlong)local_168 + 0x19) == '\0') {
            plVar5 = local_168;
            do {
              local_168 = plVar5;
              if (local_d8 <= (longlong *)local_168[4]) {
                plVar5 = (longlong *)*local_168;
                plVar13 = local_168;
              }
              else {
                plVar5 = (longlong *)local_168[2];
              }
              uVar9 = (uint)(local_d8 <= (longlong *)local_168[4]);
            } while (*(char *)((longlong)plVar5 + 0x19) == '\0');
          }
          plStack_160 = (longlong *)CONCAT44(plStack_160._4_4_,uVar9);
          if ((*(char *)((longlong)plVar13 + 0x19) != '\0') || (local_d8 < (longlong *)plVar13[4]))
          {
            if (lStack_b0 == 0x555555555555555) {
                    /* WARNING: Subroutine does not return */
              FUN_140008790();
            }
            local_e0 = 0;
            local_e8 = &local_b8;
            puVar6 = (undefined8 *)FUN_1400f3188(0x30);
            puVar6[4] = 0;
            puVar6[5] = 0;
            if (plVar14 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
              UNLOCK();
            }
            puVar6[4] = plVar10;
            puVar6[5] = plVar14;
            *puVar6 = plVar7;
            puVar6[1] = plVar7;
            puVar6[2] = plVar7;
            *(undefined2 *)(puVar6 + 3) = 0;
            local_e0 = 0;
            FUN_140007ce0(&local_b8,&local_168,puVar6);
          }
        }
        if (plVar14 != (longlong *)0x0) {
          LOCK();
          plVar10 = plVar14 + 1;
          lVar8 = *plVar10;
          *(int *)plVar10 = (int)*plVar10 + -1;
          UNLOCK();
          if ((int)lVar8 == 1) {
            (**(code **)*plVar14)(plVar14);
            LOCK();
            piVar1 = (int *)((longlong)plVar14 + 0xc);
            iVar4 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*plVar14 + 8))(plVar14);
            }
          }
        }
        if (plVar11 != (longlong *)0x0) {
          LOCK();
          plVar10 = plVar11 + 1;
          lVar8 = *plVar10;
          *(int *)plVar10 = (int)*plVar10 + -1;
          UNLOCK();
          if ((int)lVar8 == 1) {
            (**(code **)*plVar11)(plVar11);
            LOCK();
            piVar1 = (int *)((longlong)plVar11 + 0xc);
            iVar4 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*plVar11 + 8))(plVar11);
            }
          }
        }
      }
      plVar11 = local_148;
      if (local_148 != (longlong *)0x0) {
        LOCK();
        plVar10 = local_148 + 1;
        lVar8 = *plVar10;
        *(int *)plVar10 = (int)*plVar10 + -1;
        UNLOCK();
        if ((int)lVar8 == 1) {
          (**(code **)*local_148)(local_148);
          LOCK();
          piVar1 = (int *)((longlong)plVar11 + 0xc);
          iVar4 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar4 == 1) {
            (**(code **)(*plVar11 + 8))(plVar11);
          }
        }
      }
      local_140 = local_140 + 2;
    } while (local_140 != plVar15);
    plVar11 = local_138;
    lVar12 = local_130;
  }
  FUN_1400ad3a0(*(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8),*local_b8);
  lVar8 = *(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x180);
  FUN_140048f50(lVar8,lVar8 + 0x328);
  *(undefined1 *)(lVar12 + 0x108) = 0;
  FUN_1400acc80(&local_b8);
  if (plVar11 != (longlong *)0x0) {
    LOCK();
    plVar15 = plVar11 + 1;
    lVar8 = *plVar15;
    *(int *)plVar15 = (int)*plVar15 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plVar11)(plVar11);
      LOCK();
      piVar1 = (int *)((longlong)plVar11 + 0xc);
      iVar4 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plVar11 + 8))(plVar11);
      }
    }
  }
  return;
}


