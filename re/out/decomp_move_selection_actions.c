=== FUN_1400a7de0 1400a7de0

bool FUN_1400a7de0(undefined8 param_1,longlong param_2,longlong param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  longlong lVar6;
  longlong lVar7;
  
  if (*(longlong *)(param_2 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(param_2 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  plVar4 = *(longlong **)(param_2 + 0x100);
  lVar5 = *(longlong *)(*(longlong *)(param_2 + 0xf8) + 0xf0);
  lVar6 = *(longlong *)(*(longlong *)(param_2 + 0xf8) + 0xf8);
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar4 + 1;
    lVar7 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar7 == 1) {
      (**(code **)*plVar4)(plVar4);
      LOCK();
      piVar1 = (int *)((longlong)plVar4 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  if (lVar5 == lVar6) {
    return false;
  }
  return *(int *)(param_3 + 0x48) == 6;
}


=== FUN_1400a7e90 1400a7e90

undefined8 FUN_1400a7e90(longlong param_1)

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
  puVar10 = (undefined4 *)FUN_140010320(*(longlong *)(param_1 + 0x68) + 0x108,local_18,lVar5 + 0xf0)
  ;
  uVar7 = puVar10[1];
  uVar8 = puVar10[2];
  uVar9 = puVar10[3];
  *(undefined4 *)(param_1 + 0x78) = *puVar10;
  *(undefined4 *)(param_1 + 0x7c) = uVar7;
  *(undefined4 *)(param_1 + 0x80) = uVar8;
  *(undefined4 *)(param_1 + 0x84) = uVar9;
  *(undefined1 *)(lVar5 + 0x108) = 1;
  *(undefined8 *)(lVar5 + 0x110) = 0;
  *(undefined4 *)(lVar5 + 0x10c) = *(undefined4 *)(param_1 + 0x7c);
  *(undefined4 *)(lVar5 + 0x118) = 0x3f800000;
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
  return 1;
}


=== FUN_1400a7f50 1400a7f50

void FUN_1400a7f50(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  int *piVar1;
  longlong *plVar2;
  char cVar3;
  longlong lVar4;
  longlong lVar5;
  longlong *plVar6;
  int iVar7;
  float fVar8;
  float fVar9;
  undefined1 local_28 [12];
  float local_1c;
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
  fVar8 = *(float *)(*(longlong *)(param_1 + 0x68) + 0x3d8);
  FUN_140010460(*(longlong *)(param_1 + 0x68) + 0x108,local_28,(int)((float)(int)param_3 * fVar8),
                (int)((float)(int)((ulonglong)param_3 >> 0x20) * fVar8));
  local_1c = local_1c - *(float *)(param_1 + 0x18);
  cVar3 = *(char *)(*(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x180) + 0xc
                   );
  iVar7 = 0x20;
  if (cVar3 == '\0') {
    iVar7 = 0x10;
  }
  fVar9 = (float)iVar7 - *(float *)(param_1 + 0x80);
  fVar8 = (float)(int)(-(uint)(cVar3 != '\0') & 0xfffffff0) - *(float *)(param_1 + 0x78);
  if (fVar8 <= local_1c) {
    fVar8 = local_1c;
  }
  if (fVar8 <= fVar9) {
    fVar9 = fVar8;
  }
  *(int *)(lVar5 + 0x110) = (int)fVar9;
  local_10 = local_10 - *(int *)(param_1 + 0x24);
  iVar7 = -*(int *)(param_1 + 0x7c);
  if (-*(int *)(param_1 + 0x7c) <= local_10) {
    iVar7 = local_10;
  }
  *(int *)(lVar5 + 0x114) = iVar7;
  *(int *)(param_1 + 0x8c) = iVar7;
  *(float *)(param_1 + 0x88) = fVar9;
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
      iVar7 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar6 + 8))(plVar6);
      }
    }
  }
  return;
}


=== FUN_1400a80b0 1400a80b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400a80b0(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  int iVar4;
  int iVar5;
  undefined8 *puVar6;
  longlong *plVar7;
  longlong *plVar8;
  longlong lVar9;
  longlong lVar10;
  longlong *plVar11;
  longlong *plVar12;
  longlong *plVar13;
  undefined1 auStack_138 [32];
  undefined4 local_118;
  longlong local_108;
  longlong *local_100;
  int local_f8;
  int local_f4;
  longlong *local_f0;
  longlong *local_e8;
  longlong local_e0;
  longlong *local_d8;
  longlong *plStack_d0;
  longlong local_c8;
  char *local_c0;
  undefined1 local_b8;
  char local_b0 [8];
  longlong *local_a8;
  longlong *plStack_a0;
  longlong *local_98;
  longlong *plStack_90;
  longlong *local_88;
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
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_138;
  lVar10 = *(longlong *)(param_1 + 0x68);
  if (*(longlong *)(lVar10 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar10 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  local_e0 = *(longlong *)(lVar10 + 0xf8);
  local_e8 = *(longlong **)(lVar10 + 0x100);
  local_f8 = (int)*(float *)(param_1 + 0x88);
  local_a8 = *(longlong **)(local_e0 + 0xf0);
  plVar13 = *(longlong **)(local_e0 + 0xf8);
  local_108 = param_1;
  local_100 = plVar13;
  local_48 = local_e0;
  plStack_40 = local_e8;
  if (local_a8 != plVar13) {
    do {
      plVar11 = local_a8;
      local_78 = 0;
      plStack_70 = (longlong *)0x0;
      local_118 = 0;
      local_78 = FUN_1402cebe8(*local_a8,0,&ChuniChartObject::RTTI_Type_Descriptor,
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
      lVar10 = local_78;
      local_f0 = plStack_70;
      if (local_78 == 0) {
        local_68 = (longlong *)0x0;
        plStack_60 = (longlong *)0x0;
        local_118 = 0;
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
        plVar2 = plStack_60;
        plVar13 = local_68;
        if (local_68 == (longlong *)0x0) {
          local_58 = (longlong *)0x0;
          plStack_50 = (longlong *)0x0;
          local_118 = 0;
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
          plVar12 = plStack_50;
          plVar13 = local_58;
          if (local_58 == (longlong *)0x0) {
            local_98 = (longlong *)0x0;
            plStack_90 = (longlong *)0x0;
            local_118 = 0;
            local_98 = (longlong *)
                       FUN_1402cebe8(*plVar11,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                     &ChuniChartEventNoteSpeedModifier::RTTI_Type_Descriptor);
            if (local_98 == (longlong *)0x0) {
              local_98 = (longlong *)0x0;
              plStack_90 = (longlong *)0x0;
            }
            else {
              if (plVar11[1] != 0) {
                LOCK();
                piVar1 = (int *)(plVar11[1] + 8);
                *piVar1 = *piVar1 + 1;
                UNLOCK();
              }
              plStack_90 = (longlong *)plVar11[1];
            }
            plVar11 = plStack_90;
            plVar13 = local_98;
            if (local_98 != (longlong *)0x0) {
              local_f4 = *(int *)(param_1 + 0x8c) + (int)local_98[4];
              local_88 = (longlong *)0x0;
              plStack_80 = (longlong *)0x0;
              FUN_1400acdd0(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x248,&local_88,
                            (int)local_98[1]);
              plVar7 = local_88;
              if ((char)local_88[4] == '\0') {
                if (plVar11 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
                  UNLOCK();
                }
                local_88[2] = (longlong)plVar13;
                plVar8 = (longlong *)local_88[3];
                local_88[3] = (longlong)plVar11;
                if (plVar8 != (longlong *)0x0) {
                  LOCK();
                  plVar3 = plVar8 + 1;
                  lVar10 = *plVar3;
                  *(int *)plVar3 = (int)*plVar3 + -1;
                  UNLOCK();
                  if ((int)lVar10 == 1) {
                    (**(code **)*plVar8)(plVar8);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar8 + 0xc);
                    iVar4 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar4 == 1) {
                      (**(code **)(*plVar8 + 8))(plVar8);
                    }
                  }
                }
                (**(code **)(*plVar13 + 0x10))(plVar13,plVar7 + 5);
                *(undefined1 *)(plVar7 + 4) = 1;
                param_1 = local_108;
              }
              *(int *)(plVar13 + 4) = local_f4;
              (**(code **)(*plVar13 + 0x10))(plVar13);
              plVar13 = plStack_80;
              lVar10 = *(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 400);
              if (plStack_80 != (longlong *)0x0) {
                LOCK();
                *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
                UNLOCK();
              }
              local_d8 = local_88;
              plStack_d0 = plStack_80;
              if ((0 < *(int *)(lVar10 + 0x10)) && ((char)plVar7[1] == '\0')) {
                *(undefined1 *)(plVar7 + 1) = 1;
                puVar6 = *(undefined8 **)(lVar10 + 0x30);
                if (puVar6 == *(undefined8 **)(lVar10 + 0x38)) {
                  FUN_140020c00(lVar10 + 0x28,puVar6,&local_d8);
                }
                else {
                  *puVar6 = 0;
                  puVar6[1] = 0;
                  if (plStack_80 != (longlong *)0x0) {
                    LOCK();
                    *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
                    UNLOCK();
                  }
                  *puVar6 = plVar7;
                  puVar6[1] = plStack_80;
                  *(longlong *)(lVar10 + 0x30) = *(longlong *)(lVar10 + 0x30) + 0x10;
                }
              }
              plVar7 = plStack_d0;
              if (plStack_d0 != (longlong *)0x0) {
                LOCK();
                plVar8 = plStack_d0 + 1;
                lVar10 = *plVar8;
                *(int *)plVar8 = (int)*plVar8 + -1;
                UNLOCK();
                if ((int)lVar10 == 1) {
                  (**(code **)*plStack_d0)(plStack_d0);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar7 + 0xc);
                  iVar4 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar4 == 1) {
                    (**(code **)(*plVar7 + 8))(plVar7);
                  }
                }
              }
              if (plVar13 != (longlong *)0x0) {
                LOCK();
                plVar7 = plVar13 + 1;
                lVar10 = *plVar7;
                *(int *)plVar7 = (int)*plVar7 + -1;
                UNLOCK();
                if ((int)lVar10 == 1) {
                  (**(code **)*plVar13)(plVar13);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar13 + 0xc);
                  iVar4 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar4 == 1) {
                    (**(code **)(*plVar13 + 8))(plVar13);
                  }
                }
              }
            }
            if (plVar11 != (longlong *)0x0) {
              LOCK();
              plVar13 = plVar11 + 1;
              lVar10 = *plVar13;
              *(int *)plVar13 = (int)*plVar13 + -1;
              UNLOCK();
              if ((int)lVar10 == 1) {
                (**(code **)*plVar11)(plVar11);
                LOCK();
                piVar1 = (int *)((longlong)plVar11 + 0xc);
                iVar4 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar4 == 1) {
                  lVar10 = *plVar11;
                  goto LAB_1400a8913;
                }
              }
            }
          }
          else {
            iVar4 = *(int *)(param_1 + 0x8c);
            lVar10 = local_58[4];
            local_88 = (longlong *)0x0;
            plStack_80 = (longlong *)0x0;
            FUN_1400aceb0(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x238,&local_88,
                          (int)local_58[1]);
            plVar7 = local_88;
            if ((char)local_88[4] == '\0') {
              if (plVar12 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar12 + 1) = (int)plVar12[1] + 1;
                UNLOCK();
              }
              local_88[2] = (longlong)plVar13;
              plVar11 = (longlong *)local_88[3];
              local_88[3] = (longlong)plVar12;
              if (plVar11 != (longlong *)0x0) {
                LOCK();
                plVar8 = plVar11 + 1;
                lVar9 = *plVar8;
                *(int *)plVar8 = (int)*plVar8 + -1;
                UNLOCK();
                if ((int)lVar9 == 1) {
                  (**(code **)*plVar11)(plVar11);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar11 + 0xc);
                  iVar5 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar5 == 1) {
                    (**(code **)(*plVar11 + 8))(plVar11);
                  }
                }
              }
              (**(code **)(*plVar13 + 0x10))(plVar13,plVar7 + 5);
              *(undefined1 *)(plVar7 + 4) = 1;
            }
            *(int *)(plVar13 + 4) = iVar4 + (int)lVar10;
            (**(code **)(*plVar13 + 0x10))(plVar13);
            plVar11 = plStack_80;
            lVar10 = *(longlong *)(*(longlong *)(*(longlong *)(local_108 + 0x68) + 0xe8) + 400);
            if (plStack_80 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
              UNLOCK();
            }
            local_98 = local_88;
            plStack_90 = plStack_80;
            if ((0 < *(int *)(lVar10 + 0x10)) && ((char)plVar7[1] == '\0')) {
              *(undefined1 *)(plVar7 + 1) = 1;
              puVar6 = *(undefined8 **)(lVar10 + 0x30);
              if (puVar6 == *(undefined8 **)(lVar10 + 0x38)) {
                FUN_140020c00(lVar10 + 0x28,puVar6,&local_98);
              }
              else {
                *puVar6 = 0;
                puVar6[1] = 0;
                if (plStack_80 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
                  UNLOCK();
                }
                *puVar6 = plVar7;
                puVar6[1] = plStack_80;
                *(longlong *)(lVar10 + 0x30) = *(longlong *)(lVar10 + 0x30) + 0x10;
              }
            }
            plVar13 = plStack_90;
            if (plStack_90 != (longlong *)0x0) {
              LOCK();
              plVar7 = plStack_90 + 1;
              lVar10 = *plVar7;
              *(int *)plVar7 = (int)*plVar7 + -1;
              UNLOCK();
              if ((int)lVar10 == 1) {
                (**(code **)*plStack_90)(plStack_90);
                LOCK();
                piVar1 = (int *)((longlong)plVar13 + 0xc);
                iVar4 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar4 == 1) {
                  (**(code **)(*plVar13 + 8))(plVar13);
                }
              }
            }
            if (plVar11 != (longlong *)0x0) {
              LOCK();
              plVar13 = plVar11 + 1;
              lVar10 = *plVar13;
              *(int *)plVar13 = (int)*plVar13 + -1;
              UNLOCK();
              if ((int)lVar10 == 1) {
                (**(code **)*plVar11)(plVar11);
                LOCK();
                piVar1 = (int *)((longlong)plVar11 + 0xc);
                iVar4 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar4 == 1) {
                  lVar10 = *plVar11;
LAB_1400a8913:
                  (**(code **)(lVar10 + 8))(plVar11);
                }
              }
            }
          }
          if (plVar12 != (longlong *)0x0) {
            LOCK();
            plVar13 = plVar12 + 1;
            lVar10 = *plVar13;
            *(int *)plVar13 = (int)*plVar13 + -1;
            UNLOCK();
            if ((int)lVar10 == 1) {
              (**(code **)*plVar12)(plVar12);
              LOCK();
              piVar1 = (int *)((longlong)plVar12 + 0xc);
              iVar4 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar4 == 1) {
                (**(code **)(*plVar12 + 8))(plVar12);
              }
            }
          }
          plVar11 = local_a8;
        }
        else {
          iVar4 = *(int *)(param_1 + 0x8c);
          lVar10 = local_68[4];
          local_a8 = (longlong *)0x0;
          plStack_a0 = (longlong *)0x0;
          FUN_1400acf90(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x228,&local_a8,
                        (int)local_68[1]);
          plVar12 = local_a8;
          if ((char)local_a8[4] == '\0') {
            if (plVar2 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar2 + 1) = (int)plVar2[1] + 1;
              UNLOCK();
            }
            local_a8[2] = (longlong)plVar13;
            plVar7 = (longlong *)local_a8[3];
            local_a8[3] = (longlong)plVar2;
            if (plVar7 != (longlong *)0x0) {
              LOCK();
              plVar8 = plVar7 + 1;
              lVar9 = *plVar8;
              *(int *)plVar8 = (int)*plVar8 + -1;
              UNLOCK();
              if ((int)lVar9 == 1) {
                (**(code **)*plVar7)(plVar7);
                LOCK();
                piVar1 = (int *)((longlong)plVar7 + 0xc);
                iVar5 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar5 == 1) {
                  (**(code **)(*plVar7 + 8))(plVar7);
                }
              }
            }
            (**(code **)(*plVar13 + 0x10))(plVar13,plVar12 + 5);
            *(undefined1 *)(plVar12 + 4) = 1;
          }
          *(int *)(plVar13 + 4) = iVar4 + (int)lVar10;
          (**(code **)(*plVar13 + 0x10))(plVar13);
          plVar13 = plStack_a0;
          lVar10 = *(longlong *)(*(longlong *)(*(longlong *)(local_108 + 0x68) + 0xe8) + 400);
          if (plStack_a0 != (longlong *)0x0) {
            LOCK();
            *(int *)(plStack_a0 + 1) = (int)plStack_a0[1] + 1;
            UNLOCK();
          }
          local_98 = local_a8;
          plStack_90 = plStack_a0;
          if ((0 < *(int *)(lVar10 + 0x10)) && ((char)plVar12[1] == '\0')) {
            *(undefined1 *)(plVar12 + 1) = 1;
            puVar6 = *(undefined8 **)(lVar10 + 0x30);
            if (puVar6 == *(undefined8 **)(lVar10 + 0x38)) {
              FUN_140020c00(lVar10 + 0x28,puVar6,&local_98);
            }
            else {
              *puVar6 = 0;
              puVar6[1] = 0;
              if (plStack_a0 != (longlong *)0x0) {
                LOCK();
                *(int *)(plStack_a0 + 1) = (int)plStack_a0[1] + 1;
                UNLOCK();
              }
              *puVar6 = plVar12;
              puVar6[1] = plStack_a0;
              *(longlong *)(lVar10 + 0x30) = *(longlong *)(lVar10 + 0x30) + 0x10;
            }
          }
          plVar12 = plStack_90;
          if (plStack_90 != (longlong *)0x0) {
            LOCK();
            plVar7 = plStack_90 + 1;
            lVar10 = *plVar7;
            *(int *)plVar7 = (int)*plVar7 + -1;
            UNLOCK();
            if ((int)lVar10 == 1) {
              (**(code **)*plStack_90)(plStack_90);
              LOCK();
              piVar1 = (int *)((longlong)plVar12 + 0xc);
              iVar4 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar4 == 1) {
                (**(code **)(*plVar12 + 8))(plVar12);
              }
            }
          }
          if (plVar13 != (longlong *)0x0) {
            LOCK();
            plVar12 = plVar13 + 1;
            lVar10 = *plVar12;
            *(int *)plVar12 = (int)*plVar12 + -1;
            UNLOCK();
            if ((int)lVar10 == 1) {
              (**(code **)*plVar13)(plVar13);
              LOCK();
              piVar1 = (int *)((longlong)plVar13 + 0xc);
              iVar4 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar4 == 1) {
                (**(code **)(*plVar13 + 8))(plVar13);
              }
            }
          }
        }
        if (plVar2 != (longlong *)0x0) {
          LOCK();
          plVar13 = plVar2 + 1;
          lVar10 = *plVar13;
          *(int *)plVar13 = (int)*plVar13 + -1;
          UNLOCK();
          if ((int)lVar10 == 1) {
            (**(code **)*plVar2)(plVar2);
            LOCK();
            piVar1 = (int *)((longlong)plVar2 + 0xc);
            iVar4 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*plVar2 + 8))(plVar2);
            }
          }
        }
        plVar13 = local_100;
        param_1 = local_108;
      }
      else {
        local_a8 = (longlong *)0x0;
        plStack_a0 = (longlong *)0x0;
        FUN_1400ad070(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x218,&local_a8,
                      *(undefined4 *)(local_78 + 0x20));
        plVar2 = local_a8;
        FUN_1400eff70(local_a8,&local_78);
        *(int *)(lVar10 + 0x38) = *(int *)(lVar10 + 0x38) + local_f8;
        *(int *)(lVar10 + 0x4c) = *(int *)(lVar10 + 0x4c) + *(int *)(param_1 + 0x8c);
        *(uint *)(lVar10 + 0x48) = *(uint *)(lVar10 + 0x48) | 5;
        FUN_1400f00e0(plVar2);
        plVar12 = plStack_a0;
        lVar10 = *(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 400);
        if (plStack_a0 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_a0 + 1) = (int)plStack_a0[1] + 1;
          UNLOCK();
        }
        local_98 = local_a8;
        plStack_90 = plStack_a0;
        if (((plVar2 != (longlong *)0x0) && (0 < *(int *)(lVar10 + 0x10))) &&
           ((char)plVar2[1] == '\0')) {
          *(undefined1 *)(plVar2 + 1) = 1;
          puVar6 = *(undefined8 **)(lVar10 + 0x30);
          if (puVar6 == *(undefined8 **)(lVar10 + 0x38)) {
            FUN_140020c00(lVar10 + 0x28,puVar6,&local_98);
          }
          else {
            *puVar6 = 0;
            puVar6[1] = 0;
            if (plStack_a0 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_a0 + 1) = (int)plStack_a0[1] + 1;
              UNLOCK();
            }
            *puVar6 = plVar2;
            puVar6[1] = plStack_a0;
            *(longlong *)(lVar10 + 0x30) = *(longlong *)(lVar10 + 0x30) + 0x10;
          }
        }
        plVar2 = plStack_90;
        if (plStack_90 != (longlong *)0x0) {
          LOCK();
          plVar7 = plStack_90 + 1;
          lVar10 = *plVar7;
          *(int *)plVar7 = (int)*plVar7 + -1;
          UNLOCK();
          if ((int)lVar10 == 1) {
            (**(code **)*plStack_90)(plStack_90);
            LOCK();
            piVar1 = (int *)((longlong)plVar2 + 0xc);
            iVar4 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*plVar2 + 8))(plVar2);
            }
          }
        }
        if (plVar12 != (longlong *)0x0) {
          LOCK();
          plVar2 = plVar12 + 1;
          lVar10 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar10 == 1) {
            (**(code **)*plVar12)(plVar12);
            LOCK();
            piVar1 = (int *)((longlong)plVar12 + 0xc);
            iVar4 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*plVar12 + 8))(plVar12);
            }
          }
        }
      }
      plVar2 = local_f0;
      if (local_f0 != (longlong *)0x0) {
        LOCK();
        plVar12 = local_f0 + 1;
        lVar10 = *plVar12;
        *(int *)plVar12 = (int)*plVar12 + -1;
        UNLOCK();
        if ((int)lVar10 == 1) {
          (**(code **)*local_f0)(local_f0);
          LOCK();
          piVar1 = (int *)((longlong)plVar2 + 0xc);
          iVar4 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar4 == 1) {
            (**(code **)(*plVar2 + 8))(plVar2);
          }
        }
      }
      local_a8 = plVar11 + 2;
    } while (local_a8 != plVar13);
  }
  plVar2 = local_e8;
  local_b0[0] = '\0';
  lVar10 = *(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x180);
  plVar13 = *(longlong **)(lVar10 + 0x330);
  for (plVar11 = *(longlong **)(lVar10 + 0x328); plVar11 != plVar13; plVar11 = plVar11 + 2) {
    FUN_1400a8e30(plVar11,param_1);
    plVar12 = (longlong *)(*plVar11 + 0x58);
    if (*plVar12 != *(longlong *)(*plVar11 + 0x60)) {
      FUN_14004af90(plVar12,FUN_1400a8e30,param_1);
    }
  }
  local_c0 = local_b0;
  local_b8 = 0;
  lVar10 = *(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x180);
  plVar13 = *(longlong **)(lVar10 + 0x330);
  local_c8 = param_1;
  for (plVar11 = *(longlong **)(lVar10 + 0x328); plVar11 != plVar13; plVar11 = plVar11 + 2) {
    FUN_1400a9180(plVar11,&local_c8);
    plVar12 = (longlong *)(*plVar11 + 0x58);
    if (*plVar12 != *(longlong *)(*plVar11 + 0x60)) {
      FUN_14004af90(plVar12,FUN_1400a9180,&local_c8);
    }
  }
  *(undefined1 *)(local_e0 + 0x108) = 0;
  if (local_b0[0] == '\0') {
    lVar10 = *(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x180);
    FUN_140048f50(lVar10,lVar10 + 0x328);
  }
  else {
    FUN_1400cff60(*(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8));
    RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
    MessageBeep(0x40);
  }
  if (plVar2 != (longlong *)0x0) {
    LOCK();
    plVar13 = plVar2 + 1;
    lVar10 = *plVar13;
    *(int *)plVar13 = (int)*plVar13 + -1;
    UNLOCK();
    if ((int)lVar10 == 1) {
      (**(code **)*plVar2)(plVar2);
      LOCK();
      piVar1 = (int *)((longlong)plVar2 + 0xc);
      iVar4 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plVar2 + 8))(plVar2);
      }
    }
  }
  return;
}


