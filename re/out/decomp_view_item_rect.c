=== FUN_14000f570 14000f570

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 *
FUN_14000f570(longlong param_1,undefined8 *param_2,undefined8 *param_3,undefined8 *param_4,
             char param_5)

{
  int *piVar1;
  longlong *plVar2;
  longlong lVar3;
  char cVar4;
  longlong lVar5;
  int iVar6;
  longlong *plVar7;
  longlong *plVar8;
  longlong *plVar9;
  longlong *plVar10;
  int iVar11;
  longlong *plVar12;
  float fVar13;
  double dVar14;
  double dVar15;
  double dVar16;
  undefined1 auStackY_128 [32];
  undefined8 local_e8;
  undefined8 uStack_e0;
  undefined8 local_d8;
  undefined8 uStack_d0;
  undefined8 local_c8;
  undefined8 uStack_c0;
  undefined8 local_b8;
  int local_b0;
  longlong local_a8;
  tagRECT local_a0;
  ulonglong local_90;
  
  local_90 = DAT_1403f19c0 ^ (ulonglong)auStackY_128;
  local_e8 = 0;
  uStack_e0 = 0;
  local_d8 = 0;
  uStack_d0 = 0;
  local_c8 = 0;
  uStack_c0 = 0;
  plVar9 = (longlong *)0x0;
  local_b8 = 0;
  local_b0 = 0;
  local_a0.left = 0;
  local_a0.top = 0;
  local_a0.right = 0;
  local_a0.bottom = 0;
  local_a8 = param_1;
  SetRectEmpty(&local_a0);
  if (param_4 == (undefined8 *)0x0) {
    if (((*(longlong *)(param_1 + 8) == 0) || (*(longlong *)(param_1 + 0x20) == 0)) ||
       (cVar4 = FUN_14001b080(param_1,*(longlong *)(param_1 + 8),&local_e8), cVar4 == '\0'))
    goto LAB_14000fcc9;
    iVar11 = local_b0;
  }
  else {
    local_e8 = *param_4;
    uStack_e0 = param_4[1];
    local_b8 = param_4[6];
    iVar11 = *(int *)(param_4 + 7);
  }
  lVar5 = FUN_1402cebe8(*param_3,0,&ChuniChartObject::RTTI_Type_Descriptor,
                        &ChuniNote::RTTI_Type_Descriptor);
  if (lVar5 == 0) {
    lVar5 = 0;
  }
  else {
    if (param_3[1] != 0) {
      LOCK();
      piVar1 = (int *)(param_3[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar9 = (longlong *)param_3[1];
  }
  dVar15 = DAT_140398678;
  plVar8 = (longlong *)(param_1 + 8);
  if (lVar5 == 0) {
    plVar7 = (longlong *)0x0;
    lVar5 = FUN_1402cebe8(*param_3,0,&ChuniChartObject::RTTI_Type_Descriptor,
                          &ChuniChartEventBPMChange::RTTI_Type_Descriptor);
    if (lVar5 == 0) {
      lVar5 = 0;
      plVar12 = (longlong *)0x0;
    }
    else {
      if (param_3[1] != 0) {
        LOCK();
        piVar1 = (int *)(param_3[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      plVar12 = (longlong *)param_3[1];
    }
    if (lVar5 == 0) {
      lVar5 = FUN_1402cebe8(*param_3,0,&ChuniChartObject::RTTI_Type_Descriptor,
                            &ChuniChartEventTimeline::RTTI_Type_Descriptor);
      if (lVar5 == 0) {
        lVar5 = 0;
        plVar10 = (longlong *)0x0;
      }
      else {
        if (param_3[1] != 0) {
          LOCK();
          piVar1 = (int *)(param_3[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        plVar10 = (longlong *)param_3[1];
      }
      if (lVar5 == 0) {
        lVar5 = FUN_1402cebe8(*param_3,0,&ChuniChartObject::RTTI_Type_Descriptor,
                              &ChuniChartEventNoteSpeedModifier::RTTI_Type_Descriptor);
        if (lVar5 == 0) {
          lVar5 = 0;
        }
        else {
          if (param_3[1] != 0) {
            LOCK();
            piVar1 = (int *)(param_3[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          plVar7 = (longlong *)param_3[1];
        }
        if (lVar5 == 0) {
          lVar5 = FUN_1402cebe8(*param_3,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                &ChuniChartEventBeatChange::RTTI_Type_Descriptor);
          if (lVar5 == 0) {
            lVar5 = 0;
            plVar8 = (longlong *)0x0;
          }
          else {
            if (param_3[1] != 0) {
              LOCK();
              piVar1 = (int *)(param_3[1] + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            plVar8 = (longlong *)param_3[1];
          }
          if (lVar5 == 0) {
            *param_2 = 0;
            param_2[1] = 0;
            if (plVar8 != (longlong *)0x0) {
              LOCK();
              plVar2 = plVar8 + 1;
              lVar5 = *plVar2;
              *(int *)plVar2 = (int)*plVar2 + -1;
              UNLOCK();
              if ((int)lVar5 == 1) {
                (**(code **)*plVar8)(plVar8);
                LOCK();
                piVar1 = (int *)((longlong)plVar8 + 0xc);
                iVar11 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar11 == 1) {
                  (**(code **)(*plVar8 + 8))(plVar8);
                }
              }
            }
            if (plVar7 != (longlong *)0x0) {
              LOCK();
              plVar8 = plVar7 + 1;
              lVar5 = *plVar8;
              *(int *)plVar8 = (int)*plVar8 + -1;
              UNLOCK();
              if ((int)lVar5 == 1) {
                (**(code **)*plVar7)(plVar7);
                LOCK();
                piVar1 = (int *)((longlong)plVar7 + 0xc);
                iVar11 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar11 == 1) {
                  (**(code **)(*plVar7 + 8))(plVar7);
                }
              }
            }
            if (plVar10 != (longlong *)0x0) {
              LOCK();
              plVar8 = plVar10 + 1;
              lVar5 = *plVar8;
              *(int *)plVar8 = (int)*plVar8 + -1;
              UNLOCK();
              if ((int)lVar5 == 1) {
                (**(code **)*plVar10)(plVar10);
                LOCK();
                piVar1 = (int *)((longlong)plVar10 + 0xc);
                iVar11 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar11 == 1) {
                  (**(code **)(*plVar10 + 8))(plVar10);
                }
              }
            }
            if (plVar12 != (longlong *)0x0) {
              LOCK();
              plVar8 = plVar12 + 1;
              lVar5 = *plVar8;
              *(int *)plVar8 = (int)*plVar8 + -1;
              UNLOCK();
              if ((int)lVar5 == 1) {
                (**(code **)*plVar12)(plVar12);
                LOCK();
                piVar1 = (int *)((longlong)plVar12 + 0xc);
                iVar11 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar11 == 1) {
                  (**(code **)(*plVar12 + 8))(plVar12);
                }
              }
            }
            if (plVar9 == (longlong *)0x0) {
              return param_2;
            }
            LOCK();
            plVar8 = plVar9 + 1;
            lVar5 = *plVar8;
            *(int *)plVar8 = (int)*plVar8 + -1;
            UNLOCK();
            if ((int)lVar5 != 1) {
              return param_2;
            }
            (**(code **)*plVar9)(plVar9);
            LOCK();
            piVar1 = (int *)((longlong)plVar9 + 0xc);
            iVar11 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar11 == 1) {
              (**(code **)(*plVar9 + 8))(plVar9);
              return param_2;
            }
            return param_2;
          }
          iVar6 = FUN_140048ca0(*(undefined8 *)(*(longlong *)(local_a8 + 0x20) + 0x180),
                                *(undefined4 *)(lVar5 + 0x20));
          dVar15 = (double)(iVar6 - (int)local_b8) / (double)iVar11;
          dVar15 = (double)FUN_1402a8ee4((DAT_140398678 - dVar15) * (double)uStack_e0._4_4_ +
                                         (double)local_e8._4_4_ * dVar15);
          SetRect(&local_a0,(int)local_e8 + -0x56,(int)dVar15 + -0x14,(int)local_e8 + -0x20,
                  (int)dVar15);
          if (plVar8 != (longlong *)0x0) {
            LOCK();
            plVar2 = plVar8 + 1;
            lVar5 = *plVar2;
            *(int *)plVar2 = (int)*plVar2 + -1;
            UNLOCK();
            if ((int)lVar5 == 1) {
              (**(code **)*plVar8)(plVar8);
              LOCK();
              piVar1 = (int *)((longlong)plVar8 + 0xc);
              iVar11 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar11 == 1) {
                (**(code **)(*plVar8 + 8))(plVar8);
              }
            }
          }
        }
        else {
          iVar6 = *(int *)(lVar5 + 0x20);
          if ((param_5 != '\0') && (lVar5 = *plVar8, *(char *)(lVar5 + 0x108) != '\0')) {
            iVar6 = (int)((float)(iVar6 - *(int *)(lVar5 + 0x10c)) * *(float *)(lVar5 + 0x118)) +
                    *(int *)(lVar5 + 0x114) + *(int *)(lVar5 + 0x10c);
          }
          dVar15 = (double)(iVar6 - (int)local_b8) / (double)iVar11;
          dVar15 = (double)FUN_1402a8ee4((DAT_140398678 - dVar15) * (double)uStack_e0._4_4_ +
                                         (double)local_e8._4_4_ * dVar15);
          SetRect(&local_a0,(int)uStack_e0 + 100,(int)dVar15 + -0x14,(int)uStack_e0 + 0x96,
                  (int)dVar15);
        }
        if (plVar7 != (longlong *)0x0) {
          LOCK();
          plVar8 = plVar7 + 1;
          lVar5 = *plVar8;
          *(int *)plVar8 = (int)*plVar8 + -1;
          UNLOCK();
          if ((int)lVar5 == 1) {
            (**(code **)*plVar7)(plVar7);
            LOCK();
            piVar1 = (int *)((longlong)plVar7 + 0xc);
            iVar11 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar11 == 1) {
              (**(code **)(*plVar7 + 8))(plVar7);
            }
          }
        }
      }
      else {
        iVar6 = *(int *)(lVar5 + 0x20);
        if ((param_5 != '\0') && (lVar5 = *plVar8, *(char *)(lVar5 + 0x108) != '\0')) {
          iVar6 = (int)((float)(iVar6 - *(int *)(lVar5 + 0x10c)) * *(float *)(lVar5 + 0x118)) +
                  *(int *)(lVar5 + 0x114) + *(int *)(lVar5 + 0x10c);
        }
        dVar15 = (double)(iVar6 - (int)local_b8) / (double)iVar11;
        dVar15 = (double)FUN_1402a8ee4((DAT_140398678 - dVar15) * (double)uStack_e0._4_4_ +
                                       (double)local_e8._4_4_ * dVar15);
        SetRect(&local_a0,(int)uStack_e0 + 0x32,(int)dVar15 + -0x14,(int)uStack_e0 + 100,(int)dVar15
               );
      }
      if (plVar10 != (longlong *)0x0) {
        LOCK();
        plVar8 = plVar10 + 1;
        lVar5 = *plVar8;
        *(int *)plVar8 = (int)*plVar8 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar10)(plVar10);
          LOCK();
          piVar1 = (int *)((longlong)plVar10 + 0xc);
          iVar11 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar11 == 1) {
            (**(code **)(*plVar10 + 8))(plVar10);
          }
        }
      }
    }
    else {
      iVar6 = *(int *)(lVar5 + 0x20);
      if ((param_5 != '\0') && (lVar5 = *plVar8, *(char *)(lVar5 + 0x108) != '\0')) {
        iVar6 = (int)((float)(iVar6 - *(int *)(lVar5 + 0x10c)) * *(float *)(lVar5 + 0x118)) +
                *(int *)(lVar5 + 0x114) + *(int *)(lVar5 + 0x10c);
      }
      dVar15 = (double)(iVar6 - (int)local_b8) / (double)iVar11;
      dVar15 = (double)FUN_1402a8ee4((DAT_140398678 - dVar15) * (double)uStack_e0._4_4_ +
                                     (double)local_e8._4_4_ * dVar15);
      SetRect(&local_a0,(int)uStack_e0,(int)dVar15 + -0x14,(int)uStack_e0 + 0x32,(int)dVar15);
    }
    if (plVar12 != (longlong *)0x0) {
      LOCK();
      plVar8 = plVar12 + 1;
      lVar5 = *plVar8;
      *(int *)plVar8 = (int)*plVar8 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar12)(plVar12);
        LOCK();
        piVar1 = (int *)((longlong)plVar12 + 0xc);
        iVar11 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar11 == 1) {
          (**(code **)(*plVar12 + 8))(plVar12);
        }
      }
    }
  }
  else {
    iVar6 = *(int *)(lVar5 + 0x4c);
    fVar13 = (float)*(int *)(lVar5 + 0x38);
    if ((param_5 != '\0') && (lVar3 = *plVar8, *(char *)(lVar3 + 0x108) != '\0')) {
      fVar13 = (float)*(int *)(lVar3 + 0x110) + fVar13;
      iVar6 = (int)((float)(iVar6 - *(int *)(lVar3 + 0x10c)) * *(float *)(lVar3 + 0x118)) +
              *(int *)(lVar3 + 0x114) + *(int *)(lVar3 + 0x10c);
    }
    if (*(int *)(lVar5 + 0x24) == 0xb) {
      dVar15 = (double)(iVar6 - (int)local_b8) / (double)iVar11;
      dVar15 = (double)FUN_1402a8ee4((DAT_140398678 - dVar15) * (double)uStack_e0._4_4_ +
                                     (double)local_e8._4_4_ * dVar15);
      SetRect(&local_a0,(int)local_e8,(int)dVar15 + -3,(int)uStack_e0,(int)dVar15 + 3);
    }
    else {
      dVar16 = (double)(iVar6 - (int)local_b8) / (double)iVar11;
      dVar16 = (double)FUN_1402a8ee4((DAT_140398678 - dVar16) * (double)uStack_e0._4_4_ +
                                     (double)local_e8._4_4_ * dVar16);
      dVar14 = (double)((float)*(int *)(lVar5 + 0x3c) + fVar13) * DAT_140398638;
      dVar15 = (double)FUN_1402a8ee4((dVar15 - dVar14) * (double)(int)local_e8 +
                                     (double)(int)uStack_e0 * dVar14);
      dVar14 = (double)FUN_1402a8ee4();
      SetRect(&local_a0,(int)dVar14,(int)dVar16 + -3,(int)dVar15,(int)dVar16 + 3);
    }
  }
  if (plVar9 != (longlong *)0x0) {
    LOCK();
    plVar8 = plVar9 + 1;
    lVar5 = *plVar8;
    *(int *)plVar8 = (int)*plVar8 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar9)(plVar9);
      LOCK();
      piVar1 = (int *)((longlong)plVar9 + 0xc);
      iVar11 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar11 == 1) {
        (**(code **)(*plVar9 + 8))(plVar9);
      }
    }
  }
LAB_14000fcc9:
  *param_2 = local_a0._0_8_;
  param_2[1] = local_a0._8_8_;
  return param_2;
}


