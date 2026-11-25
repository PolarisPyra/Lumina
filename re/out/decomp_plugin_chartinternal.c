=== FUN_140048150 140048150

undefined8 FUN_140048150(longlong param_1,longlong *param_2)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  longlong *plVar4;
  
  lVar3 = *param_2;
  plVar4 = *(longlong **)(lVar3 + 0x78);
  *(undefined8 *)(lVar3 + 0x70) = 0;
  *(undefined8 *)(lVar3 + 0x78) = 0;
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    piVar1 = (int *)((longlong)plVar4 + 0xc);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 == 1) {
      (**(code **)(*plVar4 + 8))();
    }
  }
  plVar4 = *(longlong **)(param_1 + 0x330);
  if (plVar4 == *(longlong **)(param_1 + 0x338)) {
    FUN_1400207a0(param_1 + 0x328,plVar4,param_2);
    return 1;
  }
  *plVar4 = 0;
  plVar4[1] = 0;
  if (param_2[1] != 0) {
    LOCK();
    piVar1 = (int *)(param_2[1] + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  *plVar4 = *param_2;
  plVar4[1] = param_2[1];
  *(longlong *)(param_1 + 0x330) = *(longlong *)(param_1 + 0x330) + 0x10;
  return 1;
}


=== FUN_140048200 140048200

void FUN_140048200(longlong param_1,uint param_2)

{
  longlong *plVar1;
  longlong *plVar2;
  ulonglong uVar3;
  longlong *plVar4;
  longlong *plVar5;
  
  plVar1 = *(longlong **)(param_1 + 0x330);
  uVar3 = (ulonglong)param_2;
  for (plVar4 = *(longlong **)(param_1 + 0x328); plVar4 != plVar1; plVar4 = plVar4 + 2) {
    *(int *)(*plVar4 + 0x4c) = *(int *)(*plVar4 + 0x4c) + (int)uVar3;
    plVar5 = *(longlong **)(*plVar4 + 0x60);
    plVar2 = *(longlong **)(*plVar4 + 0x58);
    if (plVar2 != plVar5) {
      do {
        *(int *)(*plVar2 + 0x4c) = *(int *)(*plVar2 + 0x4c) + (int)uVar3;
        FUN_140047e80(*plVar2,uVar3 & 0xffffffff);
        plVar2 = plVar2 + 2;
      } while (plVar2 != plVar5);
    }
    param_2 = (uint)uVar3;
  }
  plVar1 = *(longlong **)(param_1 + 0x360);
  for (plVar4 = *(longlong **)(param_1 + 0x358); plVar4 != plVar1; plVar4 = plVar4 + 2) {
    *(int *)(*plVar4 + 0x20) = *(int *)(*plVar4 + 0x20) + param_2;
  }
  plVar1 = *(longlong **)(param_1 + 0x390);
  for (plVar4 = *(longlong **)(param_1 + 0x388); plVar4 != plVar1; plVar4 = plVar4 + 2) {
    *(int *)(*plVar4 + 0x20) = *(int *)(*plVar4 + 0x20) + param_2;
  }
  plVar1 = *(longlong **)(param_1 + 0x348);
  for (plVar4 = *(longlong **)(param_1 + 0x340); plVar4 != plVar1; plVar4 = plVar4 + 2) {
    *(int *)(*plVar4 + 0x20) = *(int *)(*plVar4 + 0x20) + param_2;
  }
  return;
}


=== FUN_1400c5f30 1400c5f30

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400c5f30(longlong param_1,longlong *param_2)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  undefined8 *puVar4;
  undefined8 uVar5;
  double dVar6;
  double dVar7;
  int iVar8;
  ulonglong uVar9;
  undefined8 *puVar10;
  longlong lVar11;
  longlong *plVar12;
  longlong *plVar13;
  longlong *plVar14;
  longlong *plVar15;
  longlong *plVar16;
  longlong *plVar17;
  bool bVar18;
  float fVar19;
  undefined1 auStack_1a8 [32];
  undefined4 local_188;
  char local_178;
  longlong local_170;
  longlong local_168;
  longlong local_160;
  undefined8 *local_158;
  longlong *local_150;
  longlong *local_148;
  longlong *local_140;
  longlong *local_138;
  longlong *local_130;
  longlong *local_128;
  longlong *local_120;
  longlong *local_118;
  longlong *local_110;
  longlong *local_108;
  longlong *local_f8;
  longlong *plStack_f0;
  longlong local_e8;
  longlong *plStack_e0;
  undefined8 *local_d8;
  longlong *plStack_d0;
  longlong *local_c8;
  longlong *plStack_c0;
  longlong *local_b8;
  longlong *plStack_b0;
  longlong *local_a8;
  longlong *local_98;
  longlong *plStack_90;
  longlong local_88;
  longlong *plStack_80;
  ulonglong local_78;
  
  dVar7 = DAT_140398678;
  local_78 = DAT_1403f19c0 ^ (ulonglong)auStack_1a8;
  local_d8 = (undefined8 *)*param_2;
  local_158 = (undefined8 *)param_2[1];
  local_170 = param_1;
  if (local_d8 != local_158) {
    do {
      puVar10 = local_d8;
      local_88 = 0;
      plStack_80 = (longlong *)0x0;
      local_188 = 0;
      local_88 = FUN_1402cebe8(*local_d8,0,&ChuniChartObject::RTTI_Type_Descriptor,
                               &ChuniNote::RTTI_Type_Descriptor);
      if (local_88 == 0) {
        local_88 = 0;
        plStack_80 = (longlong *)0x0;
      }
      else {
        if (puVar10[1] != 0) {
          LOCK();
          piVar1 = (int *)(puVar10[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        plStack_80 = (longlong *)puVar10[1];
      }
      plVar16 = plStack_80;
      if (local_88 == 0) {
        local_e8 = 0;
        plStack_e0 = (longlong *)0x0;
        local_188 = 0;
        local_e8 = FUN_1402cebe8(*puVar10,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                 &ChuniChartEventBPMChange::RTTI_Type_Descriptor);
        if (local_e8 == 0) {
          local_e8 = 0;
          plStack_e0 = (longlong *)0x0;
        }
        else {
          if (puVar10[1] != 0) {
            LOCK();
            piVar1 = (int *)(puVar10[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          plStack_e0 = (longlong *)puVar10[1];
        }
        if (local_e8 == 0) {
          local_f8 = (longlong *)0x0;
          plStack_f0 = (longlong *)0x0;
          local_188 = 0;
          local_f8 = (longlong *)
                     FUN_1402cebe8(*puVar10,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                   &ChuniChartEventTimeline::RTTI_Type_Descriptor);
          if (local_f8 == (longlong *)0x0) {
            local_f8 = (longlong *)0x0;
            plStack_f0 = (longlong *)0x0;
          }
          else {
            if (puVar10[1] != 0) {
              LOCK();
              piVar1 = (int *)(puVar10[1] + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            plStack_f0 = (longlong *)puVar10[1];
          }
          if (local_f8 == (longlong *)0x0) {
            local_c8 = (longlong *)0x0;
            plStack_c0 = (longlong *)0x0;
            local_188 = 0;
            local_c8 = (longlong *)
                       FUN_1402cebe8(*puVar10,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                     &ChuniChartEventNoteSpeedModifier::RTTI_Type_Descriptor);
            if (local_c8 == (longlong *)0x0) {
              local_c8 = (longlong *)0x0;
              plStack_c0 = (longlong *)0x0;
            }
            else {
              if (puVar10[1] != 0) {
                LOCK();
                piVar1 = (int *)(puVar10[1] + 8);
                *piVar1 = *piVar1 + 1;
                UNLOCK();
              }
              plStack_c0 = (longlong *)puVar10[1];
            }
            if (local_c8 == (longlong *)0x0) {
              local_d8 = (undefined8 *)0x0;
              plStack_d0 = (longlong *)0x0;
              local_188 = 0;
              local_d8 = (undefined8 *)
                         FUN_1402cebe8(*puVar10,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                       &ChuniChartEventBeatChange::RTTI_Type_Descriptor);
              if (local_d8 == (undefined8 *)0x0) {
                local_d8 = (undefined8 *)0x0;
                plStack_d0 = (longlong *)0x0;
              }
              else {
                if (puVar10[1] != 0) {
                  LOCK();
                  piVar1 = (int *)(puVar10[1] + 8);
                  *piVar1 = *piVar1 + 1;
                  UNLOCK();
                }
                plStack_d0 = (longlong *)puVar10[1];
              }
              plVar14 = plStack_d0;
              if (local_d8 != (undefined8 *)0x0) {
                plVar14 = (longlong *)FUN_1400f3188(0x30);
                if (plVar14 == (longlong *)0x0) {
                  plVar14 = (longlong *)0x0;
                }
                else {
                  *plVar14 = 0;
                  plVar14[1] = 0;
                  *(undefined4 *)(plVar14 + 1) = 1;
                  *(undefined4 *)((longlong)plVar14 + 0xc) = 1;
                  *plVar14 = (longlong)
                             std::_Ref_count_obj2<UndoActionEventDelete<ChuniChartEventBeatChange>_>
                             ::vftable;
                  plVar14[2] = 0;
                  plVar14[3] = 0;
                  plVar14[4] = 0;
                  plVar14[5] = 0;
                  *(undefined1 *)(plVar14 + 3) = 0;
                  plVar14[4] = 0;
                  plVar14[5] = 0;
                  plVar14[2] = (longlong)UndoActionEventDelete<ChuniChartEventBeatChange>::vftable;
                }
                plVar13 = plVar14 + 2;
                if (plStack_d0 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plStack_d0 + 1) = (int)plStack_d0[1] + 1;
                  UNLOCK();
                }
                plVar14[4] = (longlong)local_d8;
                plVar12 = (longlong *)plVar14[5];
                plVar14[5] = (longlong)plStack_d0;
                local_98 = plVar13;
                plStack_90 = plVar14;
                if (plVar12 != (longlong *)0x0) {
                  LOCK();
                  plVar15 = plVar12 + 1;
                  lVar11 = *plVar15;
                  *(int *)plVar15 = (int)*plVar15 + -1;
                  UNLOCK();
                  if ((int)lVar11 == 1) {
                    (**(code **)*plVar12)(plVar12);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar12 + 0xc);
                    iVar8 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar8 == 1) {
                      (**(code **)(*plVar12 + 8))(plVar12);
                    }
                  }
                }
                lVar11 = *(longlong *)(param_1 + 400);
                if (plVar14 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
                  UNLOCK();
                }
                local_110 = plVar13;
                local_108 = plVar14;
                if (((plVar13 != (longlong *)0x0) && (0 < *(int *)(lVar11 + 0x10))) &&
                   ((char)plVar14[3] == '\0')) {
                  *(undefined1 *)(plVar14 + 3) = 1;
                  puVar4 = *(undefined8 **)(lVar11 + 0x30);
                  if (puVar4 == *(undefined8 **)(lVar11 + 0x38)) {
                    FUN_140020c00(lVar11 + 0x28,puVar4,&local_110);
                  }
                  else {
                    *puVar4 = 0;
                    puVar4[1] = 0;
                    if (plVar14 != (longlong *)0x0) {
                      LOCK();
                      *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
                      UNLOCK();
                    }
                    *puVar4 = plVar13;
                    puVar4[1] = plVar14;
                    *(longlong *)(lVar11 + 0x30) = *(longlong *)(lVar11 + 0x30) + 0x10;
                  }
                }
                plVar13 = local_108;
                if (local_108 != (longlong *)0x0) {
                  LOCK();
                  plVar12 = local_108 + 1;
                  lVar11 = *plVar12;
                  *(int *)plVar12 = (int)*plVar12 + -1;
                  UNLOCK();
                  if ((int)lVar11 == 1) {
                    (**(code **)*local_108)(local_108);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar13 + 0xc);
                    iVar8 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar8 == 1) {
                      (**(code **)(*plVar13 + 8))(plVar13);
                    }
                  }
                }
                lVar11 = *(longlong *)(param_1 + 0x180);
                if (*(longlong **)(lVar11 + 0x370) != *(longlong **)(lVar11 + 0x378)) {
                  plVar13 = *(longlong **)(lVar11 + 0x370);
                  do {
                    plVar12 = plVar13 + 2;
                    if (*(int *)(local_d8 + 1) == *(int *)(*plVar13 + 8)) {
                      FUN_14004d050();
                      FUN_1400206a0(*(longlong *)(lVar11 + 0x378) + -0x10);
                      *(longlong *)(lVar11 + 0x378) = *(longlong *)(lVar11 + 0x378) + -0x10;
                      break;
                    }
                    plVar13 = plVar12;
                  } while (plVar12 != *(longlong **)(lVar11 + 0x378));
                }
                if (plVar14 != (longlong *)0x0) {
                  LOCK();
                  plVar13 = plVar14 + 1;
                  lVar11 = *plVar13;
                  *(int *)plVar13 = (int)*plVar13 + -1;
                  UNLOCK();
                  if ((int)lVar11 == 1) {
                    (**(code **)*plVar14)(plVar14);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar14 + 0xc);
                    iVar8 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar8 == 1) {
                      (**(code **)(*plVar14 + 8))(plVar14);
                    }
                  }
                }
                plVar14 = plStack_d0;
              }
            }
            else {
              plVar14 = (longlong *)FUN_1400f3188(0x30);
              if (plVar14 == (longlong *)0x0) {
                plVar14 = (longlong *)0x0;
              }
              else {
                *plVar14 = 0;
                plVar14[1] = 0;
                *(undefined4 *)(plVar14 + 1) = 1;
                *(undefined4 *)((longlong)plVar14 + 0xc) = 1;
                *plVar14 = (longlong)
                           std::
                           _Ref_count_obj2<UndoActionEventDelete<ChuniChartEventNoteSpeedModifier>_>
                           ::vftable;
                plVar14[2] = 0;
                plVar14[3] = 0;
                plVar14[4] = 0;
                plVar14[5] = 0;
                *(undefined1 *)(plVar14 + 3) = 0;
                plVar14[4] = 0;
                plVar14[5] = 0;
                plVar14[2] = (longlong)
                             UndoActionEventDelete<ChuniChartEventNoteSpeedModifier>::vftable;
              }
              plVar13 = plVar14 + 2;
              if (plStack_c0 != (longlong *)0x0) {
                LOCK();
                *(int *)(plStack_c0 + 1) = (int)plStack_c0[1] + 1;
                UNLOCK();
              }
              plVar14[4] = (longlong)local_c8;
              plVar12 = (longlong *)plVar14[5];
              plVar14[5] = (longlong)plStack_c0;
              local_98 = plVar13;
              plStack_90 = plVar14;
              if (plVar12 != (longlong *)0x0) {
                LOCK();
                plVar15 = plVar12 + 1;
                lVar11 = *plVar15;
                *(int *)plVar15 = (int)*plVar15 + -1;
                UNLOCK();
                if ((int)lVar11 == 1) {
                  (**(code **)*plVar12)(plVar12);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar12 + 0xc);
                  iVar8 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar8 == 1) {
                    (**(code **)(*plVar12 + 8))(plVar12);
                  }
                }
              }
              lVar11 = *(longlong *)(param_1 + 400);
              if (plVar14 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
                UNLOCK();
              }
              local_120 = plVar13;
              local_118 = plVar14;
              if (((plVar13 != (longlong *)0x0) && (0 < *(int *)(lVar11 + 0x10))) &&
                 ((char)plVar14[3] == '\0')) {
                *(undefined1 *)(plVar14 + 3) = 1;
                puVar4 = *(undefined8 **)(lVar11 + 0x30);
                if (puVar4 == *(undefined8 **)(lVar11 + 0x38)) {
                  FUN_140020c00(lVar11 + 0x28,puVar4,&local_120);
                }
                else {
                  *puVar4 = 0;
                  puVar4[1] = 0;
                  if (plVar14 != (longlong *)0x0) {
                    LOCK();
                    *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
                    UNLOCK();
                  }
                  *puVar4 = plVar13;
                  puVar4[1] = plVar14;
                  *(longlong *)(lVar11 + 0x30) = *(longlong *)(lVar11 + 0x30) + 0x10;
                }
              }
              plVar13 = local_118;
              if (local_118 != (longlong *)0x0) {
                LOCK();
                plVar12 = local_118 + 1;
                lVar11 = *plVar12;
                *(int *)plVar12 = (int)*plVar12 + -1;
                UNLOCK();
                if ((int)lVar11 == 1) {
                  (**(code **)*local_118)(local_118);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar13 + 0xc);
                  iVar8 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar8 == 1) {
                    (**(code **)(*plVar13 + 8))(plVar13);
                  }
                }
              }
              lVar11 = *(longlong *)(param_1 + 0x180);
              if (*(longlong **)(lVar11 + 0x388) != *(longlong **)(lVar11 + 0x390)) {
                plVar13 = *(longlong **)(lVar11 + 0x388);
                do {
                  plVar12 = plVar13 + 2;
                  if ((int)local_c8[1] == *(int *)(*plVar13 + 8)) {
                    FUN_14004d050();
                    FUN_1400206a0(*(longlong *)(lVar11 + 0x390) + -0x10);
                    *(longlong *)(lVar11 + 0x390) = *(longlong *)(lVar11 + 0x390) + -0x10;
                    break;
                  }
                  plVar13 = plVar12;
                } while (plVar12 != *(longlong **)(lVar11 + 0x390));
              }
            }
            if (plVar14 != (longlong *)0x0) {
              LOCK();
              plVar13 = plVar14 + 1;
              lVar11 = *plVar13;
              *(int *)plVar13 = (int)*plVar13 + -1;
              UNLOCK();
              if ((int)lVar11 == 1) {
                (**(code **)*plVar14)(plVar14);
                LOCK();
                piVar1 = (int *)((longlong)plVar14 + 0xc);
                iVar8 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar8 == 1) {
                  (**(code **)(*plVar14 + 8))(plVar14);
                }
              }
            }
            plVar14 = plStack_c0;
          }
          else {
            local_98 = (longlong *)FUN_1400f3188(0x30);
            if (local_98 == (longlong *)0x0) {
              plVar14 = (longlong *)0x0;
            }
            else {
              *local_98 = 0;
              local_98[1] = 0;
              *(undefined4 *)(local_98 + 1) = 1;
              *(undefined4 *)((longlong)local_98 + 0xc) = 1;
              *local_98 = (longlong)
                          std::_Ref_count_obj2<UndoActionEventDelete<ChuniChartEventTimeline>_>::
                          vftable;
              local_98[2] = 0;
              local_98[3] = 0;
              local_98[4] = 0;
              local_98[5] = 0;
              *(undefined1 *)(local_98 + 3) = 0;
              local_98[4] = 0;
              local_98[5] = 0;
              local_98[2] = (longlong)UndoActionEventDelete<ChuniChartEventTimeline>::vftable;
              plVar14 = local_98;
            }
            plVar13 = plVar14 + 2;
            if (plStack_f0 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_f0 + 1) = (int)plStack_f0[1] + 1;
              UNLOCK();
            }
            plVar14[4] = (longlong)local_f8;
            plVar12 = (longlong *)plVar14[5];
            plVar14[5] = (longlong)plStack_f0;
            local_c8 = plVar13;
            plStack_c0 = plVar14;
            if (plVar12 != (longlong *)0x0) {
              LOCK();
              plVar15 = plVar12 + 1;
              lVar11 = *plVar15;
              *(int *)plVar15 = (int)*plVar15 + -1;
              UNLOCK();
              if ((int)lVar11 == 1) {
                (**(code **)*plVar12)(plVar12);
                LOCK();
                piVar1 = (int *)((longlong)plVar12 + 0xc);
                iVar8 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar8 == 1) {
                  (**(code **)(*plVar12 + 8))(plVar12);
                }
              }
            }
            lVar11 = *(longlong *)(param_1 + 400);
            if (plVar14 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
              UNLOCK();
            }
            local_130 = plVar13;
            local_128 = plVar14;
            if (((plVar13 != (longlong *)0x0) && (0 < *(int *)(lVar11 + 0x10))) &&
               ((char)plVar14[3] == '\0')) {
              *(undefined1 *)(plVar14 + 3) = 1;
              puVar4 = *(undefined8 **)(lVar11 + 0x30);
              if (puVar4 == *(undefined8 **)(lVar11 + 0x38)) {
                FUN_140020c00(lVar11 + 0x28,puVar4,&local_130);
              }
              else {
                *puVar4 = 0;
                puVar4[1] = 0;
                if (plVar14 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
                  UNLOCK();
                }
                *puVar4 = plVar13;
                puVar4[1] = plVar14;
                *(longlong *)(lVar11 + 0x30) = *(longlong *)(lVar11 + 0x30) + 0x10;
              }
            }
            plVar13 = local_128;
            if (local_128 != (longlong *)0x0) {
              LOCK();
              plVar12 = local_128 + 1;
              lVar11 = *plVar12;
              *(int *)plVar12 = (int)*plVar12 + -1;
              UNLOCK();
              if ((int)lVar11 == 1) {
                (**(code **)*local_128)(local_128);
                LOCK();
                piVar1 = (int *)((longlong)plVar13 + 0xc);
                iVar8 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar8 == 1) {
                  (**(code **)(*plVar13 + 8))(plVar13);
                }
              }
            }
            lVar11 = *(longlong *)(param_1 + 0x180);
            if (*(longlong **)(lVar11 + 0x340) != *(longlong **)(lVar11 + 0x348)) {
              plVar13 = *(longlong **)(lVar11 + 0x340);
              do {
                plVar12 = plVar13 + 2;
                if ((int)local_f8[1] == *(int *)(*plVar13 + 8)) {
                  FUN_14004d050();
                  FUN_1400206a0(*(longlong *)(lVar11 + 0x348) + -0x10);
                  *(longlong *)(lVar11 + 0x348) = *(longlong *)(lVar11 + 0x348) + -0x10;
                  break;
                }
                plVar13 = plVar12;
              } while (plVar12 != *(longlong **)(lVar11 + 0x348));
            }
          }
          if (plVar14 != (longlong *)0x0) {
            LOCK();
            plVar13 = plVar14 + 1;
            lVar11 = *plVar13;
            *(int *)plVar13 = (int)*plVar13 + -1;
            UNLOCK();
            if ((int)lVar11 == 1) {
              (**(code **)*plVar14)(plVar14);
              LOCK();
              piVar1 = (int *)((longlong)plVar14 + 0xc);
              iVar8 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar8 == 1) {
                (**(code **)(*plVar14 + 8))(plVar14);
              }
            }
          }
          plVar14 = plStack_f0;
        }
        else {
          local_98 = (longlong *)FUN_1400f3188(0x30);
          if (local_98 == (longlong *)0x0) {
            plVar14 = (longlong *)0x0;
          }
          else {
            *local_98 = 0;
            local_98[1] = 0;
            *(undefined4 *)(local_98 + 1) = 1;
            *(undefined4 *)((longlong)local_98 + 0xc) = 1;
            *local_98 = (longlong)
                        std::_Ref_count_obj2<UndoActionEventDelete<ChuniChartEventBPMChange>_>::
                        vftable;
            local_98[2] = 0;
            local_98[3] = 0;
            local_98[4] = 0;
            local_98[5] = 0;
            *(undefined1 *)(local_98 + 3) = 0;
            local_98[4] = 0;
            local_98[5] = 0;
            local_98[2] = (longlong)UndoActionEventDelete<ChuniChartEventBPMChange>::vftable;
            plVar14 = local_98;
          }
          plVar13 = plVar14 + 2;
          if (plStack_e0 != (longlong *)0x0) {
            LOCK();
            *(int *)(plStack_e0 + 1) = (int)plStack_e0[1] + 1;
            UNLOCK();
          }
          plVar14[4] = local_e8;
          plVar12 = (longlong *)plVar14[5];
          plVar14[5] = (longlong)plStack_e0;
          local_f8 = plVar13;
          plStack_f0 = plVar14;
          if (plVar12 != (longlong *)0x0) {
            LOCK();
            plVar15 = plVar12 + 1;
            lVar11 = *plVar15;
            *(int *)plVar15 = (int)*plVar15 + -1;
            UNLOCK();
            if ((int)lVar11 == 1) {
              (**(code **)*plVar12)(plVar12);
              LOCK();
              piVar1 = (int *)((longlong)plVar12 + 0xc);
              iVar8 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar8 == 1) {
                (**(code **)(*plVar12 + 8))(plVar12);
              }
            }
          }
          lVar11 = *(longlong *)(param_1 + 400);
          if (plVar14 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
            UNLOCK();
          }
          local_140 = plVar13;
          local_138 = plVar14;
          if (((plVar13 != (longlong *)0x0) && (0 < *(int *)(lVar11 + 0x10))) &&
             ((char)plVar14[3] == '\0')) {
            *(undefined1 *)(plVar14 + 3) = 1;
            puVar4 = *(undefined8 **)(lVar11 + 0x30);
            if (puVar4 == *(undefined8 **)(lVar11 + 0x38)) {
              FUN_140020c00(lVar11 + 0x28,puVar4,&local_140);
            }
            else {
              *puVar4 = 0;
              puVar4[1] = 0;
              if (plVar14 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
                UNLOCK();
              }
              *puVar4 = plVar13;
              puVar4[1] = plVar14;
              *(longlong *)(lVar11 + 0x30) = *(longlong *)(lVar11 + 0x30) + 0x10;
            }
          }
          plVar13 = local_138;
          if (local_138 != (longlong *)0x0) {
            LOCK();
            plVar12 = local_138 + 1;
            lVar11 = *plVar12;
            *(int *)plVar12 = (int)*plVar12 + -1;
            UNLOCK();
            if ((int)lVar11 == 1) {
              (**(code **)*local_138)(local_138);
              LOCK();
              piVar1 = (int *)((longlong)plVar13 + 0xc);
              iVar8 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar8 == 1) {
                (**(code **)(*plVar13 + 8))(plVar13);
              }
            }
          }
          lVar11 = *(longlong *)(param_1 + 0x180);
          if (*(longlong **)(lVar11 + 0x358) != *(longlong **)(lVar11 + 0x360)) {
            plVar13 = *(longlong **)(lVar11 + 0x358);
            do {
              plVar12 = plVar13 + 2;
              if (*(int *)(local_e8 + 8) == *(int *)(*plVar13 + 8)) {
                FUN_14004d050();
                FUN_1400206a0(*(longlong *)(lVar11 + 0x360) + -0x10);
                *(longlong *)(lVar11 + 0x360) = *(longlong *)(lVar11 + 0x360) + -0x10;
                break;
              }
              plVar13 = plVar12;
            } while (plVar12 != *(longlong **)(lVar11 + 0x360));
          }
        }
        if (plVar14 != (longlong *)0x0) {
          LOCK();
          plVar13 = plVar14 + 1;
          lVar11 = *plVar13;
          *(int *)plVar13 = (int)*plVar13 + -1;
          UNLOCK();
          if ((int)lVar11 == 1) {
            (**(code **)*plVar14)(plVar14);
            LOCK();
            piVar1 = (int *)((longlong)plVar14 + 0xc);
            iVar8 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar14 + 8))(plVar14);
            }
          }
        }
        plVar14 = plStack_e0;
        if (plStack_e0 != (longlong *)0x0) {
          LOCK();
          plVar13 = plStack_e0 + 1;
          lVar11 = *plVar13;
          *(int *)plVar13 = (int)*plVar13 + -1;
          UNLOCK();
          if ((int)lVar11 == 1) {
            (**(code **)*plStack_e0)(plStack_e0);
            LOCK();
            piVar1 = (int *)((longlong)plVar14 + 0xc);
            iVar8 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              lVar11 = *plVar14;
LAB_1400c71c8:
              (**(code **)(lVar11 + 8))(plVar14);
            }
          }
        }
LAB_1400c71cc:
        if (plVar16 != (longlong *)0x0) {
          LOCK();
          plVar14 = plVar16 + 1;
          lVar11 = *plVar14;
          *(int *)plVar14 = (int)*plVar14 + -1;
          UNLOCK();
          if ((int)lVar11 == 1) {
            (**(code **)*plVar16)(plVar16);
            LOCK();
            piVar1 = (int *)((longlong)plVar16 + 0xc);
            iVar8 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar16 + 8))(plVar16);
            }
          }
        }
      }
      else {
        local_e8 = 0;
        plStack_e0 = (longlong *)0x0;
        lVar11 = *(longlong *)(local_88 + 0x78);
        if (lVar11 != 0) {
          iVar8 = *(int *)(lVar11 + 8);
          do {
            if (iVar8 == 0) goto LAB_1400c604a;
            LOCK();
            iVar2 = *(int *)(lVar11 + 8);
            bVar18 = iVar8 == iVar2;
            if (bVar18) {
              *(int *)(lVar11 + 8) = iVar8 + 1;
            }
            else {
              iVar8 = iVar2;
            }
            UNLOCK();
          } while (!bVar18);
          local_e8 = *(longlong *)(local_88 + 0x70);
          plStack_e0 = *(longlong **)(local_88 + 0x78);
        }
LAB_1400c604a:
        plVar14 = plStack_e0;
        lVar11 = local_e8;
        if (1 < *(int *)(local_88 + 0x28) - 5U) {
LAB_1400c643f:
          local_98 = (longlong *)FUN_1400f3188(0x40);
          if (local_98 == (longlong *)0x0) {
            plVar13 = (longlong *)0x0;
          }
          else {
            *local_98 = 0;
            local_98[1] = 0;
            *(undefined4 *)(local_98 + 1) = 1;
            *(undefined4 *)((longlong)local_98 + 0xc) = 1;
            *local_98 = (longlong)std::_Ref_count_obj2<UndoActionNoteDelete>::vftable;
            local_98[2] = 0;
            local_98[3] = 0;
            local_98[4] = 0;
            local_98[5] = 0;
            local_98[6] = 0;
            local_98[7] = 0;
            *(undefined1 *)(local_98 + 3) = 0;
            local_98[4] = 0;
            local_98[5] = 0;
            local_98[6] = 0;
            local_98[7] = 0;
            local_98[2] = (longlong)UndoActionNoteDelete::vftable;
            plVar13 = local_98;
          }
          plVar16 = plVar13 + 2;
          local_f8 = plVar16;
          plStack_f0 = plVar13;
          FUN_1400f01f0(plVar16,&local_88);
          lVar3 = *(longlong *)(param_1 + 400);
          if (plVar13 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar13 + 1) = (int)plVar13[1] + 1;
            UNLOCK();
          }
          local_150 = plVar16;
          local_148 = plVar13;
          if (((plVar16 != (longlong *)0x0) && (0 < *(int *)(lVar3 + 0x10))) &&
             ((char)plVar13[3] == '\0')) {
            *(undefined1 *)(plVar13 + 3) = 1;
            puVar4 = *(undefined8 **)(lVar3 + 0x30);
            if (puVar4 == *(undefined8 **)(lVar3 + 0x38)) {
              FUN_140020c00(lVar3 + 0x28,puVar4,&local_150);
            }
            else {
              *puVar4 = 0;
              puVar4[1] = 0;
              if (plVar13 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar13 + 1) = (int)plVar13[1] + 1;
                UNLOCK();
              }
              *puVar4 = plVar16;
              puVar4[1] = plVar13;
              *(longlong *)(lVar3 + 0x30) = *(longlong *)(lVar3 + 0x30) + 0x10;
            }
          }
          plVar16 = local_148;
          if (local_148 != (longlong *)0x0) {
            LOCK();
            plVar12 = local_148 + 1;
            lVar3 = *plVar12;
            *(int *)plVar12 = (int)*plVar12 + -1;
            UNLOCK();
            if ((int)lVar3 == 1) {
              (**(code **)*local_148)(local_148);
              LOCK();
              piVar1 = (int *)((longlong)plVar16 + 0xc);
              iVar8 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar8 == 1) {
                (**(code **)(*plVar16 + 8))(plVar16);
              }
            }
          }
          plVar16 = plStack_80;
          if (lVar11 == 0) {
            lVar11 = *(longlong *)(param_1 + 0x180);
            if (plStack_80 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
              UNLOCK();
            }
            for (plVar12 = *(longlong **)(lVar11 + 0x328);
                (plVar12 != *(longlong **)(lVar11 + 0x330) && (*plVar12 != local_88));
                plVar12 = plVar12 + 2) {
            }
            if (plStack_80 != (longlong *)0x0) {
              LOCK();
              plVar15 = plStack_80 + 1;
              lVar3 = *plVar15;
              *(int *)plVar15 = (int)*plVar15 + -1;
              UNLOCK();
              if ((int)lVar3 == 1) {
                (**(code **)*plStack_80)(plStack_80);
                LOCK();
                piVar1 = (int *)((longlong)plVar16 + 0xc);
                iVar8 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar8 == 1) {
                  (**(code **)(*plVar16 + 8))(plVar16);
                }
              }
            }
            if (plVar12 != *(longlong **)(lVar11 + 0x330)) {
              FUN_14004d050(plVar12 + 2,*(longlong **)(lVar11 + 0x330),plVar12);
              FUN_1400206a0(*(longlong *)(lVar11 + 0x330) + -0x10);
              *(longlong *)(lVar11 + 0x330) = *(longlong *)(lVar11 + 0x330) + -0x10;
            }
          }
          else {
            if (plStack_80 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
              UNLOCK();
            }
            for (plVar12 = *(longlong **)(lVar11 + 0x58);
                (plVar12 != *(longlong **)(lVar11 + 0x60) && (*plVar12 != local_88));
                plVar12 = plVar12 + 2) {
            }
            if (plStack_80 != (longlong *)0x0) {
              LOCK();
              plVar15 = plStack_80 + 1;
              lVar3 = *plVar15;
              *(int *)plVar15 = (int)*plVar15 + -1;
              UNLOCK();
              if ((int)lVar3 == 1) {
                (**(code **)*plStack_80)(plStack_80);
                LOCK();
                piVar1 = (int *)((longlong)plVar16 + 0xc);
                iVar8 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar8 == 1) {
                  (**(code **)(*plVar16 + 8))(plVar16);
                }
              }
            }
            if (plVar12 != *(longlong **)(lVar11 + 0x60)) {
              FUN_14004d050(plVar12 + 2,*(longlong **)(lVar11 + 0x60),plVar12);
              FUN_1400206a0(*(longlong *)(lVar11 + 0x60) + -0x10);
              *(longlong *)(lVar11 + 0x60) = *(longlong *)(lVar11 + 0x60) + -0x10;
            }
            uVar5 = *(undefined8 *)(param_1 + 0x180);
            FUN_140047d60(lVar11,&local_168);
            local_b8 = (longlong *)0x0;
            plStack_b0 = (longlong *)0x0;
            local_a8 = (longlong *)0x0;
            FUN_1400adcc0(&local_b8,1);
            *local_b8 = 0;
            local_b8[1] = 0;
            if (local_160 != 0) {
              LOCK();
              *(int *)(local_160 + 8) = *(int *)(local_160 + 8) + 1;
              UNLOCK();
            }
            *local_b8 = local_168;
            local_b8[1] = local_160;
            plStack_b0 = local_b8 + 2;
            FUN_140048f50(uVar5,&local_b8);
            FUN_1400201d0(&local_b8);
            _eh_vector_destructor_iterator_(&local_168,0x10,1,FUN_1400048c0);
          }
          if (plVar13 != (longlong *)0x0) {
            LOCK();
            plVar12 = plVar13 + 1;
            lVar11 = *plVar12;
            *(int *)plVar12 = (int)*plVar12 + -1;
            UNLOCK();
            if ((int)lVar11 == 1) {
              (**(code **)*plVar13)(plVar13);
              LOCK();
              piVar1 = (int *)((longlong)plVar13 + 0xc);
              iVar8 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar8 == 1) {
                (**(code **)(*plVar13 + 8))(plVar13);
              }
            }
          }
          if (plVar14 != (longlong *)0x0) {
            LOCK();
            plVar13 = plVar14 + 1;
            lVar11 = *plVar13;
            *(int *)plVar13 = (int)*plVar13 + -1;
            UNLOCK();
            if ((int)lVar11 == 1) {
              (**(code **)*plVar14)(plVar14);
              LOCK();
              piVar1 = (int *)((longlong)plVar14 + 0xc);
              iVar8 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar8 == 1) {
                lVar11 = *plVar14;
                goto LAB_1400c71c8;
              }
            }
          }
          goto LAB_1400c71cc;
        }
        if (local_e8 != 0) {
          uVar9 = *(longlong *)(local_e8 + 0x60) - *(longlong *)(local_e8 + 0x58) >> 4;
          if (1 < uVar9) {
            puVar10 = (undefined8 *)((uVar9 - 2) * 0x10 + *(longlong *)(local_e8 + 0x58));
            if (puVar10[1] != 0) {
              LOCK();
              piVar1 = (int *)(puVar10[1] + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            plVar16 = (longlong *)*puVar10;
            plVar13 = (longlong *)puVar10[1];
            local_f8 = (longlong *)0x0;
            plStack_f0 = (longlong *)0x0;
            local_c8 = plVar16;
            plStack_c0 = plVar13;
            FUN_1400ad070(local_170 + 0x218,&local_f8,(int)plVar16[4]);
            plVar12 = local_f8;
            FUN_1400eff70(local_f8,&local_c8);
            if ((*(int *)(lVar11 + 0x24) == 10) && ((int)plVar16[5] == 2)) {
              local_b8 = (longlong *)0x0;
              plStack_b0 = (longlong *)0x0;
              local_a8 = (longlong *)0x0;
              local_178 = '\0';
              plVar15 = *(longlong **)(lVar11 + 0x58);
              local_98 = *(longlong **)(lVar11 + 0x60);
              if (plVar15 != local_98) {
                plVar12 = (longlong *)0x0;
                plVar17 = plVar14;
                do {
                  lVar3 = *plVar15;
                  plVar14 = local_b8;
                  if (*(int *)(lVar3 + 0x28) == 2) {
                    plVar14 = plVar17;
                    if (plVar12 == local_a8) {
                      FUN_1400207a0(&local_b8,plVar12,plVar15);
                      plVar12 = plStack_b0;
                    }
                    else {
                      *plVar12 = 0;
                      plVar12[1] = 0;
                      if (plVar15[1] != 0) {
                        LOCK();
                        piVar1 = (int *)(plVar15[1] + 8);
                        *piVar1 = *piVar1 + 1;
                        UNLOCK();
                      }
                      *plVar12 = *plVar15;
                      plVar12[1] = plVar15[1];
                      plStack_b0 = plStack_b0 + 2;
                      plVar12 = plStack_b0;
                    }
                  }
                  else {
                    for (; plVar14 != plVar12; plVar14 = plVar14 + 2) {
                      if ((longlong *)*plVar14 == plVar16) {
                        dVar6 = (double)(((float)*(int *)(*plVar14 + 0x4c) -
                                         (float)*(int *)(lVar11 + 0x4c)) /
                                        ((float)*(int *)(lVar3 + 0x4c) -
                                        (float)*(int *)(lVar11 + 0x4c)));
                        fVar19 = floorf((float)((double)*(int *)(lVar3 + 0x38) * dVar6 +
                                               (double)*(int *)(lVar11 + 0x38) * (dVar7 - dVar6)));
                        *(int *)(plVar16 + 7) = (int)fVar19;
                        fVar19 = floorf((float)((double)*(int *)(lVar11 + 0x3c) * (dVar7 - dVar6) +
                                               (double)*(int *)(*plVar15 + 0x3c) * dVar6));
                        *(int *)((longlong)plVar16 + 0x3c) = (int)fVar19;
                        local_178 = '\x01';
                        plVar12 = plStack_b0;
                        break;
                      }
                    }
                    plVar14 = local_b8;
                    if (local_b8 != plVar12) {
                      do {
                        FUN_1400206a0(plVar14);
                        plVar14 = plVar14 + 2;
                      } while (plVar14 != plVar12);
                      plStack_b0 = local_b8;
                      plVar12 = local_b8;
                    }
                    if (plVar15[1] != 0) {
                      LOCK();
                      piVar1 = (int *)(plVar15[1] + 8);
                      *piVar1 = *piVar1 + 1;
                      UNLOCK();
                      plVar12 = plStack_b0;
                    }
                    lVar11 = *plVar15;
                    plVar14 = (longlong *)plVar15[1];
                    local_e8 = lVar11;
                    plStack_e0 = plVar14;
                    if (plVar17 != (longlong *)0x0) {
                      LOCK();
                      plVar12 = plVar17 + 1;
                      lVar3 = *plVar12;
                      *(int *)plVar12 = (int)*plVar12 + -1;
                      UNLOCK();
                      if ((int)lVar3 == 1) {
                        (**(code **)*plVar17)(plVar17);
                        LOCK();
                        piVar1 = (int *)((longlong)plVar17 + 0xc);
                        iVar8 = *piVar1;
                        *piVar1 = *piVar1 + -1;
                        UNLOCK();
                        if (iVar8 == 1) {
                          (**(code **)(*plVar17 + 8))(plVar17);
                        }
                      }
                      plVar12 = plStack_b0;
                    }
                    if (local_178 != '\0') break;
                  }
                  plVar15 = plVar15 + 2;
                  plVar17 = plVar14;
                } while (plVar15 != local_98);
                plVar12 = local_f8;
              }
              FUN_1400201d0(&local_b8);
            }
            *(undefined4 *)(plVar16 + 5) = 5;
            FUN_1400f00e0(plVar12,&local_c8);
            plVar16 = plStack_f0;
            param_1 = local_170;
            lVar3 = *(longlong *)(local_170 + 400);
            if (plStack_f0 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_f0 + 1) = (int)plStack_f0[1] + 1;
              UNLOCK();
            }
            local_98 = local_f8;
            plStack_90 = plStack_f0;
            if (((plVar12 != (longlong *)0x0) && (0 < *(int *)(lVar3 + 0x10))) &&
               ((char)plVar12[1] == '\0')) {
              *(undefined1 *)(plVar12 + 1) = 1;
              puVar10 = *(undefined8 **)(lVar3 + 0x30);
              if (puVar10 == *(undefined8 **)(lVar3 + 0x38)) {
                FUN_140020c00(lVar3 + 0x28,puVar10,&local_98);
              }
              else {
                *puVar10 = 0;
                puVar10[1] = 0;
                if (plStack_f0 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plStack_f0 + 1) = (int)plStack_f0[1] + 1;
                  UNLOCK();
                }
                *puVar10 = plVar12;
                puVar10[1] = plStack_f0;
                *(longlong *)(lVar3 + 0x30) = *(longlong *)(lVar3 + 0x30) + 0x10;
              }
            }
            plVar12 = plStack_90;
            if (plStack_90 != (longlong *)0x0) {
              LOCK();
              plVar15 = plStack_90 + 1;
              lVar3 = *plVar15;
              *(int *)plVar15 = (int)*plVar15 + -1;
              UNLOCK();
              if ((int)lVar3 == 1) {
                (**(code **)*plStack_90)(plStack_90);
                LOCK();
                piVar1 = (int *)((longlong)plVar12 + 0xc);
                iVar8 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar8 == 1) {
                  (**(code **)(*plVar12 + 8))(plVar12);
                }
              }
            }
            if (plVar16 != (longlong *)0x0) {
              LOCK();
              plVar12 = plVar16 + 1;
              lVar3 = *plVar12;
              *(int *)plVar12 = (int)*plVar12 + -1;
              UNLOCK();
              if ((int)lVar3 == 1) {
                (**(code **)*plVar16)(plVar16);
                LOCK();
                piVar1 = (int *)((longlong)plVar16 + 0xc);
                iVar8 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar8 == 1) {
                  (**(code **)(*plVar16 + 8))(plVar16);
                }
              }
            }
            if (plVar13 != (longlong *)0x0) {
              LOCK();
              plVar16 = plVar13 + 1;
              lVar3 = *plVar16;
              *(int *)plVar16 = (int)*plVar16 + -1;
              UNLOCK();
              if ((int)lVar3 == 1) {
                (**(code **)*plVar13)(plVar13);
                LOCK();
                piVar1 = (int *)((longlong)plVar13 + 0xc);
                iVar8 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar8 == 1) {
                  (**(code **)(*plVar13 + 8))(plVar13);
                }
              }
            }
            puVar10 = local_d8;
            goto LAB_1400c643f;
          }
        }
        if (plStack_e0 != (longlong *)0x0) {
          LOCK();
          plVar13 = plStack_e0 + 1;
          lVar11 = *plVar13;
          *(int *)plVar13 = (int)*plVar13 + -1;
          UNLOCK();
          if ((int)lVar11 == 1) {
            (**(code **)*plStack_e0)(plStack_e0);
            LOCK();
            piVar1 = (int *)((longlong)plVar14 + 0xc);
            iVar8 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar14 + 8))(plVar14);
            }
          }
        }
        if (plVar16 != (longlong *)0x0) {
          LOCK();
          plVar14 = plVar16 + 1;
          lVar11 = *plVar14;
          *(int *)plVar14 = (int)*plVar14 + -1;
          UNLOCK();
          if ((int)lVar11 == 1) {
            (**(code **)*plVar16)(plVar16);
            LOCK();
            piVar1 = (int *)((longlong)plVar16 + 0xc);
            iVar8 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar8 == 1) {
              (**(code **)(*plVar16 + 8))(plVar16);
            }
          }
        }
      }
      local_d8 = puVar10 + 2;
    } while (local_d8 != local_158);
  }
  return 1;
}


=== FUN_14004cee0 14004cee0

undefined8 * FUN_14004cee0(undefined8 *param_1)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  undefined8 *puVar5;
  longlong *plVar6;
  undefined8 *puVar7;
  longlong *plVar8;
  undefined8 *puVar9;
  undefined8 *puVar10;
  
  *param_1 = 0;
  param_1[1] = 0;
  puVar5 = (undefined8 *)FUN_1400f3188(0x98);
  puVar9 = param_1 + 1;
  if (puVar5 == (undefined8 *)0x0) {
    puVar7 = (undefined8 *)0x10;
    *puVar9 = 0;
    *param_1 = 0x10;
    puVar10 = (undefined8 *)0x10;
  }
  else {
    *puVar5 = 0;
    puVar5[1] = 0;
    *puVar5 = std::
              _Ref_count_obj2<`public:_static_class_std::shared_ptr<ChuniNote>___cdecl_ChuniChartObject::create<ChuniNote>(void)'::`2'::DummyClass>
              ::vftable;
    *(undefined4 *)(puVar5 + 1) = 1;
    *(undefined4 *)((longlong)puVar5 + 0xc) = 1;
    puVar5[2] = `public:_static_class_std::shared_ptr<ChuniNote>___cdecl_ChuniChartObject::create<ChuniNote>(void)'
                ::__l2::DummyClass::vftable;
    puVar7 = puVar5 + 2;
    *(undefined4 *)(puVar5 + 3) = 0;
    puVar5[4] = 0;
    puVar5[5] = 0;
    puVar5[6] = 0;
    puVar5[7] = 0;
    puVar5[8] = 0;
    *(undefined4 *)(puVar5 + 9) = 0;
    *(undefined4 *)((longlong)puVar5 + 0x4c) = 1;
    puVar5[10] = 0x50;
    puVar5[0xb] = 0;
    *(undefined4 *)(puVar5 + 0xc) = 0;
    puVar5[0xd] = 0;
    puVar5[0xe] = 0;
    puVar5[0xf] = 0;
    puVar5[0x10] = 0;
    puVar5[0x11] = 0;
    puVar5[0x12] = 0;
    *param_1 = puVar7;
    *puVar9 = puVar5;
    if (puVar7 == (undefined8 *)0x0) {
      plVar8 = (longlong *)0x0;
      puVar10 = (undefined8 *)0x0;
      goto LAB_14004cfd3;
    }
    puVar10 = puVar7;
    if (puVar5 != (undefined8 *)0x0) {
      LOCK();
      *(int *)(puVar5 + 1) = *(int *)(puVar5 + 1) + 1;
      UNLOCK();
      puVar7 = (undefined8 *)*param_1;
    }
  }
  plVar8 = (longlong *)*puVar9;
LAB_14004cfd3:
  plVar6 = (longlong *)0x0;
  puVar9 = (undefined8 *)0x0;
  if (plVar8 != (longlong *)0x0) {
    LOCK();
    *(int *)((longlong)plVar8 + 0xc) = *(int *)((longlong)plVar8 + 0xc) + 1;
    UNLOCK();
    plVar6 = plVar8;
    puVar9 = puVar10;
  }
  plVar3 = (longlong *)puVar7[3];
  puVar7[2] = puVar9;
  puVar7[3] = plVar6;
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    piVar1 = (int *)((longlong)plVar3 + 0xc);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 == 1) {
      (**(code **)(*plVar3 + 8))(plVar3);
    }
  }
  if (plVar8 != (longlong *)0x0) {
    LOCK();
    plVar6 = plVar8 + 1;
    lVar4 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar8)(plVar8);
      LOCK();
      piVar1 = (int *)((longlong)plVar8 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar8 + 8))(plVar8);
      }
    }
  }
  return param_1;
}


=== FUN_1400d6270 1400d6270

undefined8 FUN_1400d6270(undefined8 param_1,undefined8 *param_2,undefined8 *param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  undefined8 uVar4;
  longlong *plVar5;
  longlong lVar6;
  undefined8 *puVar7;
  
  if (param_3 == (undefined8 *)0x0) {
    return 0;
  }
  puVar7 = (undefined8 *)FUN_1400f3188(0x28);
  if (puVar7 != (undefined8 *)0x0) {
    puVar7[4] = 0;
    *puVar7 = CMargretePluginNoteImpl::vftable;
    puVar7[1] = 0;
    puVar7[2] = 0;
    puVar7[3] = 0;
  }
  if (*(code **)*puVar7 == FUN_1400d4f10) {
    *(int *)(puVar7 + 4) = *(int *)(puVar7 + 4) + 1;
  }
  else {
    (**(code **)*puVar7)(puVar7);
  }
  puVar7[3] = param_1;
  if (param_2[1] != 0) {
    LOCK();
    piVar1 = (int *)(param_2[1] + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  uVar4 = param_2[1];
  plVar5 = (longlong *)puVar7[2];
  puVar7[1] = *param_2;
  puVar7[2] = uVar4;
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar5 + 1;
    lVar6 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plVar5)(plVar5);
      LOCK();
      piVar1 = (int *)((longlong)plVar5 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  *param_3 = puVar7;
  return 1;
}


=== FUN_140048650 140048650

void FUN_140048650(longlong param_1,longlong *param_2)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  longlong lVar5;
  longlong *plVar6;
  
  plVar6 = *(longlong **)(param_1 + 0x388);
  do {
    if (plVar6 == *(longlong **)(param_1 + 0x390)) {
LAB_140048705:
      plVar6 = *(longlong **)(param_1 + 0x390);
      if (plVar6 == *(longlong **)(param_1 + 0x398)) {
        FUN_1400207a0((undefined8 *)(param_1 + 0x388),plVar6,param_2);
        return;
      }
      *plVar6 = 0;
      plVar6[1] = 0;
      if (param_2[1] != 0) {
        LOCK();
        piVar1 = (int *)(param_2[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      *plVar6 = *param_2;
      plVar6[1] = param_2[1];
      *(longlong *)(param_1 + 0x390) = *(longlong *)(param_1 + 0x390) + 0x10;
      return;
    }
    if (*(int *)(*param_2 + 0x20) == *(int *)(*plVar6 + 0x20)) {
      if (plVar6[1] != 0) {
        LOCK();
        piVar1 = (int *)(plVar6[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      plVar3 = (longlong *)plVar6[1];
      lVar4 = *plVar6;
      if (plVar3 != (longlong *)0x0) {
        LOCK();
        plVar6 = plVar3 + 1;
        lVar5 = *plVar6;
        *(int *)plVar6 = (int)*plVar6 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar3)(plVar3);
          LOCK();
          piVar1 = (int *)((longlong)plVar3 + 0xc);
          iVar2 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar2 == 1) {
            (**(code **)(*plVar3 + 8))(plVar3);
          }
        }
      }
      if (lVar4 != 0) {
        return;
      }
      goto LAB_140048705;
    }
    plVar6 = plVar6 + 2;
  } while( true );
}


